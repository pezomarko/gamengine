//! Where the time before the first frame goes (WEB.md 9.1). A mark is a stage's name and
//! the milliseconds at which it was over, counted from the page's navigation in a browser
//! (`performance.now()`) and from the first mark natively. They are taken once each, cost
//! a clock read, and are printed on the report line (`marks=name:ms,...`), which is how a
//! gate says which stage grew when the time to enter a place does.

use std::cell::RefCell;

thread_local! {
    static MARKS: RefCell<Vec<(&'static str, f64)>> = const { RefCell::new(Vec::new()) };
}

#[cfg(target_arch = "wasm32")]
fn now_ms() -> f64 {
    web_sys::window()
        .and_then(|w| w.performance())
        .map_or(0.0, |p| p.now())
}

#[cfg(not(target_arch = "wasm32"))]
fn now_ms() -> f64 {
    thread_local! {
        static START: std::time::Instant = std::time::Instant::now();
    }
    START.with(|s| s.elapsed().as_secs_f64() * 1000.0)
}

/// The stage `name` is over now. A name marked before keeps its first time.
pub fn mark(name: &'static str) {
    let now = now_ms();
    MARKS.with(|m| {
        let mut m = m.borrow_mut();
        if !m.iter().any(|(n, _)| *n == name) {
            m.push((name, now));
        }
    });
}

/// `name:ms,name:ms` in the order the stages ended; `-` when none was marked.
pub fn line() -> String {
    MARKS.with(|m| {
        let m = m.borrow();
        if m.is_empty() {
            return "-".to_string();
        }
        m.iter()
            .map(|(n, ms)| format!("{n}:{ms:.0}"))
            .collect::<Vec<_>>()
            .join(",")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stage_is_marked_once_and_the_line_keeps_their_order() {
        assert_eq!(line(), "-");
        mark("map");
        mark("mesh");
        mark("map");
        let said = line();
        let parts: Vec<&str> = said.split(',').collect();
        assert_eq!(parts.len(), 2);
        assert!(parts[0].starts_with("map:") && parts[1].starts_with("mesh:"));
        let ms = |p: &str| p.split(':').nth(1).unwrap().parse::<f64>().unwrap();
        assert!(ms(parts[0]) <= ms(parts[1]));
    }
}
