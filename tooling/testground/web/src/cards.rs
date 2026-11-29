//! The counter, whose count shows a click was handled by Rust, and the cards whose code runs as
//! WebAssembly in the page: the island, and the float kernels.

use std::cell::RefCell;
use std::rc::Rc;

use rydshift::web::sys::HtmlInputElement;

use crate::page::{Page, PageError, show};
use crate::{Counter, byte_counts, checksum};

const INPUT: &str = "an <input>";

pub fn wire(page: &Page) -> Result<(), PageError> {
    counter(page)?;
    island(page)?;
    kernels(page)
}

/// A handler whose count shows whether the program still runs: once it has ended, a click
/// changes nothing.
fn counter(page: &Page) -> Result<(), PageError> {
    let counter = Rc::new(RefCell::new(Counter::default()));
    let result = page.element("counter-result")?;
    page.on_click("counter-increment", move || {
        let mut counter = counter.borrow_mut();
        counter.increment();
        show(&result, &format!("Counter: {}", counter.get()));
    })
}

/// The island's functions, called from Rust: each call goes into the crate's WebAssembly.
fn island(page: &Page) -> Result<(), PageError> {
    let text: HtmlInputElement = page.get("island-text", INPUT)?;
    let result = page.element("island-result")?;
    page.on_click("island-checksum", {
        let (text, result) = (text.clone(), result.clone());
        move || show(&result, &format!("Checksum: {}", checksum(&text.value())))
    })?;
    page.on_click("island-counts", move || {
        let counts: Vec<String> = byte_counts(&text.value())
            .iter()
            .map(|(byte, count)| format!("{byte}x{count}"))
            .collect();
        show(&result, &format!("Bytes: {}", counts.join(" ")));
    })
}

/// Float functions the build calls Rust's own code compiled to WebAssembly for, in place of the
/// runtime's port.
fn kernels(page: &Page) -> Result<(), PageError> {
    let base: HtmlInputElement = page.get("kernel-base", INPUT)?;
    let exponent: HtmlInputElement = page.get("kernel-exponent", INPUT)?;
    let result = page.element("kernel-result")?;
    page.on_click("kernel-compute", move || {
        let computed = match (base.value().parse::<f32>(), exponent.value().parse::<f32>()) {
            (Ok(base), Ok(exponent)) => format!(
                "powf {:?} tanh {:?} exp2 {:?}",
                base.powf(exponent),
                (base / exponent).tanh(),
                f64::from(base).exp2()
            ),
            (Err(error), _) | (_, Err(error)) => format!("Not a number: {error}"),
        };
        show(&result, &computed);
    })
}
