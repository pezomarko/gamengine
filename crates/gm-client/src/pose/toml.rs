//! A reader of the content's tables that says where in the text each value stands: what is
//! saved is written over that place and nothing else is touched. It reads what the tables
//! use of TOML (tables, lists of tables, inline tables, lists, strings on one line, numbers,
//! true and false) and refuses the rest; the tests hold it to gm-content's own reader. (The
//! client links no TOML reader, and one that writes would weigh more than the whole bench.)

use std::ops::Range;

/// A value and the bytes of the text it is written in.
#[derive(Clone, Debug)]
pub struct Item {
    pub value: Value,
    pub span: Range<usize>,
}

#[derive(Clone, Debug)]
pub enum Value {
    Num(f64),
    Text(String),
    Bool(bool),
    List(Vec<Item>),
    Map(Vec<(String, Item)>),
}

impl Item {
    pub fn num(&self) -> Option<f32> {
        match self.value {
            Value::Num(n) => Some(n as f32),
            _ => None,
        }
    }

    pub fn text(&self) -> Option<&str> {
        match &self.value {
            Value::Text(t) => Some(t),
            _ => None,
        }
    }

    pub fn yes(&self) -> bool {
        matches!(self.value, Value::Bool(true))
    }

    /// The items of a list; none of anything else.
    pub fn list(&self) -> &[Item] {
        match &self.value {
            Value::List(items) => items,
            _ => &[],
        }
    }

    /// The entries of an inline table; none of anything else.
    pub fn map(&self) -> &[(String, Item)] {
        match &self.value {
            Value::Map(entries) => entries,
            _ => &[],
        }
    }

    pub fn get(&self, key: &str) -> Option<&Item> {
        find(self.map(), key)
    }

    /// So many numbers in a list, or nothing.
    pub fn nums<const N: usize>(&self) -> Option<[f32; N]> {
        let nums: Vec<f32> = self.list().iter().filter_map(Item::num).collect();
        nums.try_into().ok()
    }

    pub fn texts(&self) -> Vec<String> {
        let texts = self.list().iter().filter_map(Item::text);
        texts.map(str::to_string).collect()
    }
}

pub fn find<'a>(entries: &'a [(String, Item)], key: &str) -> Option<&'a Item> {
    entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}

/// A `[path]` or a `[[path]]` and what stands under it.
#[derive(Clone, Debug, Default)]
pub struct Section {
    pub path: Vec<String>,
    pub entries: Vec<(String, Item)>,
    /// The first byte of its head, and of the line after it.
    pub head: usize,
    pub body: usize,
}

impl Section {
    pub fn get(&self, key: &str) -> Option<&Item> {
        find(&self.entries, key)
    }

    /// The first byte after its last line.
    pub fn end(&self, text: &str) -> usize {
        let last = self.entries.last().map(|(_, item)| item.span.end);
        last.map_or(self.body, |at| {
            text[at..].find('\n').map_or(text.len(), |n| at + n + 1)
        })
    }
}

/// The sections of a table in the order they are written; the first is what stands before
/// any head.
pub fn read(text: &str) -> Result<Vec<Section>, String> {
    let mut r = Reader {
        text,
        bytes: text.as_bytes(),
        at: 0,
    };
    let mut out = vec![Section::default()];
    loop {
        r.blank();
        let Some(b) = r.peek() else { return Ok(out) };
        if b == b'[' {
            let head = r.at;
            let path = r.head()?;
            r.line_end()?;
            let body = r.at;
            out.push(Section {
                path,
                entries: Vec::new(),
                head,
                body,
            });
            continue;
        }
        let entry = r.entry()?;
        r.line_end()?;
        if let Some(section) = out.last_mut() {
            if section.get(&entry.0).is_some() {
                return r.fail("a key that is written twice");
            }
            section.entries.push(entry);
        }
    }
}

struct Reader<'a> {
    text: &'a str,
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.at).copied()
    }

    fn fail<T>(&self, why: &str) -> Result<T, String> {
        let line = self.bytes[..self.at.min(self.bytes.len())]
            .iter()
            .filter(|b| **b == b'\n')
            .count();
        Err(format!("line {}: {why}", line + 1))
    }

    fn take(&mut self, b: u8) -> bool {
        let is = self.peek() == Some(b);
        self.at += usize::from(is);
        is
    }

    fn spaces(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t')) {
            self.at += 1;
        }
    }

    /// Past spaces, line ends and comments.
    fn blank(&mut self) {
        while let Some(b) = self.peek() {
            match b {
                b' ' | b'\t' | b'\r' | b'\n' => self.at += 1,
                b'#' => self.comment(),
                _ => return,
            }
        }
    }

    fn comment(&mut self) {
        while self.peek().is_some_and(|b| b != b'\n') {
            self.at += 1;
        }
    }

    /// The rest of a line holds nothing but a comment.
    fn line_end(&mut self) -> Result<(), String> {
        self.spaces();
        if self.peek() == Some(b'#') {
            self.comment();
        }
        self.take(b'\r');
        if self.peek().is_none() || self.take(b'\n') {
            return Ok(());
        }
        self.fail("something stands after the value")
    }

    fn head(&mut self) -> Result<Vec<String>, String> {
        self.take(b'[');
        let list = self.take(b'[');
        let mut path = Vec::new();
        loop {
            self.spaces();
            path.push(self.key()?);
            self.spaces();
            if !self.take(b'.') {
                break;
            }
        }
        if self.take(b']') && (!list || self.take(b']')) {
            return Ok(path);
        }
        self.fail("the head of a table is not closed")
    }

    fn key(&mut self) -> Result<String, String> {
        if self.peek() == Some(b'"') {
            return self.string();
        }
        let from = self.at;
        while (self.peek()).is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') {
            self.at += 1;
        }
        match self.at > from {
            true => Ok(self.text[from..self.at].to_string()),
            false => self.fail("a key was expected"),
        }
    }

    fn entry(&mut self) -> Result<(String, Item), String> {
        let key = self.key()?;
        self.spaces();
        if !self.take(b'=') {
            return self.fail("`=` was expected after a key");
        }
        self.spaces();
        Ok((key, self.item()?))
    }

    fn item(&mut self) -> Result<Item, String> {
        let from = self.at;
        let value = match self.peek() {
            Some(b'"') => Value::Text(self.string()?),
            Some(b'[') => Value::List(self.several(b']', Self::item)?),
            Some(b'{') => Value::Map(self.several(b'}', Self::entry)?),
            _ => self.word()?,
        };
        if let Value::Map(entries) = &value
            && (entries.iter().enumerate()).any(|(i, (k, _))| find(&entries[..i], k).is_some())
        {
            return self.fail("a key that is written twice");
        }
        Ok(Item {
            value,
            span: from..self.at,
        })
    }

    /// What stands between two brackets, a comma after each but the last (or after it too).
    fn several<T>(
        &mut self,
        end: u8,
        one: impl Fn(&mut Self) -> Result<T, String>,
    ) -> Result<Vec<T>, String> {
        self.at += 1;
        let mut out = Vec::new();
        loop {
            self.blank();
            if self.take(end) {
                return Ok(out);
            }
            out.push(one(self)?);
            self.blank();
            if !self.take(b',') && self.peek() != Some(end) {
                return self.fail("a comma or the closing bracket was expected");
            }
        }
    }

    fn string(&mut self) -> Result<String, String> {
        self.at += 1;
        let mut out = String::new();
        let mut from = self.at;
        loop {
            match self.peek() {
                Some(b'"') => {
                    out.push_str(&self.text[from..self.at]);
                    self.at += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    out.push_str(&self.text[from..self.at]);
                    out.push(match self.bytes.get(self.at + 1) {
                        Some(b'n') => '\n',
                        Some(b't') => '\t',
                        Some(b'"') => '"',
                        Some(b'\\') => '\\',
                        _ => return self.fail("an escape this reader does not know"),
                    });
                    self.at += 2;
                    from = self.at;
                }
                None | Some(b'\n') => return self.fail("a text is not closed"),
                Some(_) => self.at += 1,
            }
        }
    }

    fn word(&mut self) -> Result<Value, String> {
        let from = self.at;
        while (self.peek())
            .is_some_and(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.' | b'_'))
        {
            self.at += 1;
        }
        let word = &self.text[from..self.at];
        match word {
            "true" => Ok(Value::Bool(true)),
            "false" => Ok(Value::Bool(false)),
            _ => match word.replace('_', "").parse::<f64>() {
                Ok(n) if (n as f32).is_finite() => Ok(Value::Num(n)),
                _ => self.fail("a value was expected"),
            },
        }
    }
}
