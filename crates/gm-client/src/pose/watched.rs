//! A thread beside the frames whose panic is told instead of ending the bench: the program that
//! is shipped is built to abort at a panic, on whatever thread, and what is not saved would go
//! with it. So a watched thread that panics tells why and then stands still for good.

use std::cell::RefCell;
use std::panic::{PanicHookInfo, set_hook, take_hook};
use std::sync::Once;

type Told = Box<dyn FnOnce(String)>;

thread_local! {
    /// Who is told of this thread's panic; none: it is not watched.
    static TOLD: RefCell<Option<Told>> = const { RefCell::new(None) };
}

/// `work` on a thread of its own; `told`: why it panicked, if it does.
pub fn spawn(told: impl FnOnce(String) + Send + 'static, work: impl FnOnce() + Send + 'static) {
    static HOOK: Once = Once::new();
    HOOK.call_once(|| {
        let before = take_hook();
        set_hook(Box::new(move |info| {
            before(info);
            let told = TOLD.try_with(|t| t.try_borrow_mut().ok()?.take());
            let Ok(Some(told)) = told else { return };
            told(why(info));
            // (Out of here it would end the program; and what it held it holds on to: whoever is
            // told asks no such thread again. Where a panic unwinds, the thread ends by itself.)
            #[cfg(panic = "abort")]
            loop {
                std::thread::park();
            }
        }));
    });
    std::thread::spawn(move || {
        TOLD.set(Some(Box::new(told)));
        work();
        TOLD.set(None);
    });
}

fn why(info: &PanicHookInfo<'_>) -> String {
    let words = info.payload();
    let words = (words.downcast_ref::<&str>().map(|s| s.to_string()))
        .or_else(|| words.downcast_ref::<String>().cloned());
    let words = words.unwrap_or("a panic without words".into());
    let place = info.location().map(|l| format!(", {l}"));
    format!("{words}{}", place.unwrap_or_default())
}
