use super::*;

/// Where an item's picture comes from (LOOK.md 4): the bundle's manifest, by the item's
/// template (a whole thing) or its first material (a part); none without a bundle.
#[derive(Clone, Copy, Default)]
pub struct ItemLooks<'a> {
    pub manifest: Option<&'a gm_model::manifest::Manifest>,
}

impl ItemLooks<'_> {
    pub fn icon(&self, item: &ItemSummary) -> Option<String> {
        let m = self.manifest?;
        if item.place == PLACE_NONE {
            let (_, material) = item.components.first()?;
            m.material(material)?.icon.clone()
        } else {
            m.template(&item.template)?.icon.clone()
        }
    }

    /// The thing a grid shows for an item, said as its row was (`sword  slash +2.0%  worn`).
    pub fn thing(&self, item: &ItemSummary) -> SlotThing {
        let worn = if item.worn { "  worn" } else { "" };
        SlotThing {
            id: item.id,
            key: key(item),
            name: name(item),
            said: format!("{}  {}{worn}", name(item), headline(item)),
            icon: self.icon(item),
            worn: item.worn,
            mark: item.worn.then_some(SlotMark::Worn),
            // A weapon this build's hands are not for looks it (EQUIPMENT.md 2): dim,
            // with the warning's rim. It is still picked, dragged (to store, to sell)
            // and read.
            off: !item.fits,
            bad: !item.fits,
            ..Default::default()
        }
    }
}

/// The lines of an item's tooltip (LOOK.md 2.4): what it is, what it does, what is made
/// of; and what is worn in its place, when `worn` (the inventory) is known.
pub(crate) fn tooltip_lines(
    item: &ItemSummary,
    worn: Option<&[ItemSummary]>,
) -> Vec<(String, [f32; 4])> {
    let mut lines = vec![(name(item), ui::FOCUS), (item.what.clone(), ui::TEXT)];
    for d in &item.does {
        lines.push((d.clone(), ui::TEXT));
    }
    // Whose hands a weapon is for (EQUIPMENT.md 2): the hub's words, true for everyone.
    if !item.hands.is_empty() {
        lines.push((format!("hands: {}", item.hands), ui::FOCUS));
    }
    if let (true, Some(worn)) = (item.place != PLACE_NONE && !item.worn, worn) {
        let now = worn
            .iter()
            .find(|w| w.worn && w.place == item.place && w.id != item.id);
        lines.push(match now {
            Some(w) => (format!("you wear: {}", w.does.join("  ")), ui::FAINT),
            None => ("you wear nothing in its place".to_string(), ui::FAINT),
        });
    }
    lines.push((made_of(item), ui::FAINT));
    lines
}

/// Silver as a person reads it (ECONOMY.md 2): its units, the largest first, each in its
/// own colour, and never a long row of digits.
pub fn coin_parts(silver: i64) -> Vec<(String, [f32; 4])> {
    let silver = silver.max(0);
    let (gold, rest) = (silver / SILVER_PER_GOLD, silver % SILVER_PER_GOLD);
    let mut parts = Vec::new();
    if gold > 0 {
        // Thousands of gold in threes: a digit more or less is seen.
        let digits = gold.to_string();
        let mut grouped = String::new();
        for (i, c) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i).is_multiple_of(3) {
                grouped.push(',');
            }
            grouped.push(c);
        }
        parts.push((format!("{grouped} g"), GOLD));
    }
    if rest > 0 || parts.is_empty() {
        parts.push((format!("{rest} s"), SILVER));
    }
    parts
}

#[cfg(test)]
pub(super) fn coin_words(silver: i64) -> String {
    let parts: Vec<String> = coin_parts(silver).into_iter().map(|(t, _)| t).collect();
    parts.join(" ")
}

/// A price for a row with room for `room` characters: whole when it fits; otherwise its
/// largest units and a `+` that says there is more (the line under the list has all of it,
/// and that is the price a purchase is made at). Never a number cut in the middle.
pub fn coin_row(silver: i64, room: usize) -> String {
    let mut parts: Vec<String> = coin_parts(silver).into_iter().map(|(t, _)| t).collect();
    let whole = parts.join(" ");
    if whole.chars().count() <= room {
        return whole;
    }
    while parts.len() > 1 {
        parts.pop();
        let short = format!("{}+", parts.join(" "));
        if short.chars().count() <= room {
            return short;
        }
    }
    format!("{}+", parts[0])
}

/// What two fields of gold and silver say, in silver (an empty field is none of that
/// unit); `None` when it is no amount the hub would take.
pub(crate) fn silver_of(fields: &[String; 2]) -> Option<i64> {
    let part = |text: &str| -> Option<i64> {
        if text.is_empty() {
            Some(0)
        } else {
            text.parse().ok()
        }
    };
    let total = part(&fields[0])?
        .checked_mul(SILVER_PER_GOLD)?
        .checked_add(part(&fields[1])?)?;
    (0..=MAX_PRICE).contains(&total).then_some(total)
}

/// The two fields a price is named in (gold, silver: digits only), across `r`; their ids
/// are `<id>.gold` and `<id>.silver`.
pub(crate) fn coin_fields<C: Canvas>(
    ui: &mut Ui<'_, C>,
    id: &crate::ui::Id,
    r: Rect,
    gap: f32,
    fields: &mut [String; 2],
) {
    let w = (r.w - gap) / 2.0;
    for (i, (label, digits)) in [("gold", 10), ("silver", 2)].into_iter().enumerate() {
        let at = Rect::new(r.x + i as f32 * (w + gap), r.y, w, r.h);
        ui.text_field(
            Id::of(id, label),
            at,
            label,
            &mut fields[i],
            Field::number(digits),
        );
    }
}

/// A material without its layer, as a word: `shard/boss_scale` is `boss scale`.
pub(crate) fn material(id: &str) -> String {
    id.rsplit('/').next().unwrap_or(id).replace('_', " ")
}

/// What a row calls the item: its template, or for a part what it is made of.
/// What an item is, for its cell's id (`bag.item.sword`): its template, or its material
/// when it is a part.
pub(crate) fn key(item: &ItemSummary) -> String {
    match (item.place, item.components.first()) {
        (PLACE_NONE, Some((_, m))) if item.cap == 0 => m.clone(),
        _ => item.template.clone(),
    }
}

pub(crate) fn name(item: &ItemSummary) -> String {
    match (item.place, item.components.first()) {
        // A stack says how many (MODES.md 11.1).
        _ if item.cap > 0 => format!("{} ×{}", item.template, item.quantity),
        (PLACE_NONE, Some((_, m))) => material(m),
        _ => item.template.clone(),
    }
}

/// The row's word for it: the strongest thing it does, or what it is.
/// A place's name, as the equipment's slots and the UI scripts call it (EQUIPMENT.md 4).
pub(super) fn place_name(code: u8) -> &'static str {
    place_index(code).map_or("", |i| PLACE_NAMES[i])
}

pub(crate) fn headline(item: &ItemSummary) -> &str {
    item.does.first().unwrap_or(&item.what)
}

pub(crate) fn made_of(item: &ItemSummary) -> String {
    let parts: Vec<String> = item.components.iter().map(|(_, m)| material(m)).collect();
    format!("of {}", parts.join(", "))
}

/// The same thing stays picked when a list is filled again; when it is not in the list
/// any more, nothing is.
pub(crate) fn keep<T>(list: &[T], picked: &mut usize, was: Option<i64>, id: impl Fn(&T) -> i64) {
    if let Some(was) = was {
        *picked = list.iter().position(|x| id(x) == was).unwrap_or(NONE);
    }
}
