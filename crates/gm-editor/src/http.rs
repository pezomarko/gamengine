//! A small HTTP/1.1 server on the loopback for the editor's page (docs/EDITOR.md 3): one
//! request a connection, answered and closed. It serves one person at this machine, so it
//! refuses everything that does not come from the page it gave out: the `Host` must be the
//! address it listens on, an `Origin`, when a browser sends one, must be that address too, and
//! every request must carry the token printed in the page's URL at the start (a page open in
//! another tab of the same browser can send requests to 127.0.0.1, and this program writes
//! files and runs builds).

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

/// What a request asked.
#[derive(Debug, Default)]
pub struct Request {
    pub method: String,
    /// The path without its query.
    pub path: String,
    /// The query's pairs, decoded.
    pub query: BTreeMap<String, String>,
    /// The headers, their names in small letters.
    pub headers: BTreeMap<String, String>,
    pub body: Vec<u8>,
}

impl Request {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).map(String::as_str)
    }

    /// A query value, or none.
    pub fn arg(&self, name: &str) -> Option<&str> {
        self.query.get(name).map(String::as_str)
    }
}

/// What is answered.
pub struct Response {
    pub status: u16,
    pub content_type: &'static str,
    pub body: Vec<u8>,
}

impl Response {
    pub fn json(v: &serde_json::Value) -> Response {
        Response {
            status: 200,
            content_type: "application/json",
            body: v.to_string().into_bytes(),
        }
    }

    pub fn html(text: &str) -> Response {
        Response {
            status: 200,
            content_type: "text/html; charset=utf-8",
            body: text.as_bytes().to_vec(),
        }
    }

    pub fn png(bytes: Vec<u8>) -> Response {
        Response {
            status: 200,
            content_type: "image/png",
            body: bytes,
        }
    }

    pub fn error(status: u16, text: &str) -> Response {
        Response {
            status,
            content_type: "text/plain; charset=utf-8",
            body: text.as_bytes().to_vec(),
        }
    }
}

/// The most a request may carry (the page's edits are small).
const MAX_BODY: usize = 1 << 20;
const MAX_HEAD: usize = 64 << 10;

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        409 => "Conflict",
        413 => "Payload Too Large",
        _ => "Internal Server Error",
    }
}

/// `%xx` and `+` undone.
pub fn url_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < b.len() => {
                let hex = std::str::from_utf8(&b[i + 1..i + 3]).ok();
                match hex.and_then(|h| u8::from_str_radix(h, 16).ok()) {
                    Some(v) => {
                        out.push(v);
                        i += 2;
                    }
                    None => out.push(b'%'),
                }
            }
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn parse_query(q: &str) -> BTreeMap<String, String> {
    q.split('&')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (k, v) = p.split_once('=').unwrap_or((p, ""));
            (url_decode(k), url_decode(v))
        })
        .collect()
}

/// A request read from a stream, or why it could not be.
fn read_request(stream: &mut TcpStream) -> Result<Request, (u16, String)> {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    let head_end = loop {
        let n = stream.read(&mut chunk).map_err(|e| (400, e.to_string()))?;
        if n == 0 {
            return Err((400, "the request ended before its headers".into()));
        }
        buf.extend_from_slice(&chunk[..n]);
        if let Some(k) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break k + 4;
        }
        if buf.len() > MAX_HEAD {
            return Err((413, "the headers are too long".into()));
        }
    };
    let head = String::from_utf8_lossy(&buf[..head_end]).into_owned();
    let mut lines = head.split("\r\n");
    let first = lines.next().unwrap_or("");
    let mut parts = first.split(' ');
    let method = parts.next().unwrap_or("").to_string();
    let target = parts.next().unwrap_or("");
    if method.is_empty() || target.is_empty() {
        return Err((400, format!("not a request line: {first:?}")));
    }
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let mut headers = BTreeMap::new();
    for l in lines {
        if let Some((k, v)) = l.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }
    let len: usize = headers
        .get("content-length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    if len > MAX_BODY {
        return Err((413, "the body is too long".into()));
    }
    let mut body = buf[head_end..].to_vec();
    while body.len() < len {
        let n = stream.read(&mut chunk).map_err(|e| (400, e.to_string()))?;
        if n == 0 {
            return Err((400, "the request ended before its body".into()));
        }
        body.extend_from_slice(&chunk[..n]);
    }
    body.truncate(len);
    Ok(Request {
        method,
        path: url_decode(path),
        query: parse_query(query),
        headers,
        body,
    })
}

fn write_response(stream: &mut TcpStream, r: &Response) {
    let head = format!(
        "HTTP/1.1 {} {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\n\
         X-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
        r.status,
        reason(r.status),
        r.content_type,
        r.body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(&r.body);
    let _ = stream.flush();
}

/// Whether a request is the page's own: the right host, the right origin (if any) and the
/// token, in the query or in the `X-Token` header.
pub fn allowed(req: &Request, address: &str, token: &str) -> Result<(), &'static str> {
    let host_ok = |h: &str| h == address || h == address.replace("127.0.0.1", "localhost");
    match req.header("host") {
        Some(h) if host_ok(h) => {}
        _ => return Err("the Host header is not this program's address"),
    }
    if let Some(o) = req.header("origin")
        && !(o.strip_prefix("http://").is_some_and(host_ok) || o == "null")
    {
        return Err("the Origin header is not this program's page");
    }
    let given = req.header("x-token").or_else(|| req.arg("token"));
    if given != Some(token) {
        return Err("no token, or not this start's token: open the URL the program printed");
    }
    Ok(())
}

/// Serve until the listener fails: each connection on a thread of its own, answered by
/// `handle`. `handle` sees every request; it is its job to call [`allowed`].
pub fn serve(listener: TcpListener, handle: impl Fn(&Request) -> Response + Send + Sync + 'static) {
    let handle = std::sync::Arc::new(handle);
    for conn in listener.incoming() {
        let mut stream = match conn {
            Ok(s) => s,
            Err(e) => {
                eprintln!("gm-editor: a connection failed: {e}");
                continue;
            }
        };
        let handle = handle.clone();
        std::thread::spawn(move || {
            let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(30)));
            let response = match read_request(&mut stream) {
                Ok(req) => handle(&req),
                Err((status, why)) => Response::error(status, &why),
            };
            write_response(&mut stream, &response);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(host: Option<&str>, origin: Option<&str>, token: Option<&str>) -> Request {
        let mut r = Request::default();
        if let Some(h) = host {
            r.headers.insert("host".into(), h.into());
        }
        if let Some(o) = origin {
            r.headers.insert("origin".into(), o.into());
        }
        if let Some(t) = token {
            r.headers.insert("x-token".into(), t.into());
        }
        r
    }

    #[test]
    fn only_the_page_s_own_requests_are_allowed() {
        let a = "127.0.0.1:28053";
        assert!(allowed(&req(Some(a), None, Some("t")), a, "t").is_ok());
        assert!(
            allowed(
                &req(
                    Some("localhost:28053"),
                    Some("http://localhost:28053"),
                    Some("t")
                ),
                a,
                "t"
            )
            .is_ok()
        );
        assert!(allowed(&req(Some(a), None, Some("u")), a, "t").is_err());
        assert!(allowed(&req(Some(a), None, None), a, "t").is_err());
        assert!(allowed(&req(Some("evil.test"), None, Some("t")), a, "t").is_err());
        assert!(allowed(&req(Some(a), Some("http://evil.test"), Some("t")), a, "t").is_err());
        let mut q = req(Some(a), None, None);
        q.query.insert("token".into(), "t".into());
        assert!(allowed(&q, a, "t").is_ok());
    }

    #[test]
    fn the_query_is_decoded() {
        let q = parse_query("a=1&b=x%20y&c=p+q&d");
        assert_eq!(q["a"], "1");
        assert_eq!(q["b"], "x y");
        assert_eq!(q["c"], "p q");
        assert_eq!(q["d"], "");
        assert_eq!(url_decode("%zz%4"), "%zz%4");
    }
}
