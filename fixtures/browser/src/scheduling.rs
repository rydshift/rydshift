//! Timers, frames and tasks, and a promise only some engines give.

use std::cell::Cell;
use std::rc::Rc;

use rydshift_browser::render::AnimationFrame;
use rydshift_browser::sys::{
    BooleanOrScrollIntoViewOptions, Element, ScrollBehavior, ScrollIntoViewOptions, Window,
};
use rydshift_browser::timers::{Interval, Timeout};
use rydshift_browser::{Error, task};

/// Ticks every `milliseconds` until the guard goes, and runs `done` once after a second.
pub fn tick(
    window: &Window,
    milliseconds: i32,
    ticks: Rc<Cell<u32>>,
) -> Result<(Interval, Timeout), Error> {
    let scope = window.as_global();
    let interval = Interval::new(scope, milliseconds, move || {
        ticks.set(ticks.get().saturating_add(1))
    })?;
    let timeout = Timeout::new(scope, 1000, || {})?;
    Ok((interval, timeout))
}

/// Draws on the next frame.
pub fn frame(window: &Window, drawn: Rc<Cell<f64>>) -> Result<AnimationFrame, Error> {
    AnimationFrame::request(window, move |timestamp| drawn.set(timestamp))
}

/// Scrolls `element` into view smoothly, and waits for it where the engine says when it ends.
pub fn reveal(window: &Window, element: &Element) {
    let options = ScrollIntoViewOptions {
        behavior: Some(ScrollBehavior::Smooth),
        ..ScrollIntoViewOptions::default()
    };
    let scrolled = element.scroll_into_view_with_arg(BooleanOrScrollIntoViewOptions::from(options));
    task::spawn_local(window.as_global(), async move {
        if let Some(scrolled) = scrolled {
            scrolled.await;
        }
    });
}
