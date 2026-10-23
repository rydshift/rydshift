//! The cards the page had before Rust drove it: a user, a counter, arithmetic, a greeting, and
//! the island.

use std::cell::RefCell;
use std::rc::Rc;

use rydshift_browser::sys::HtmlInputElement;

use crate::page::{Page, PageError, show};
use crate::{
    Counter, User, add, byte_counts, checked_factorial, checksum, greet, is_even, multiply,
};

const INPUT: &str = "an <input>";

/// What a button of the counter card does to the counter.
type CounterAction = fn(&mut Counter);

/// What a button of the math card computes from its two numbers.
type Operation = fn(i32, i32) -> i32;

pub fn wire(page: &Page) -> Result<(), PageError> {
    user(page)?;
    counter(page)?;
    math(page)?;
    greeting(page)?;
    island(page)?;
    kernels(page)
}

fn user(page: &Page) -> Result<(), PageError> {
    let name: HtmlInputElement = page.get("user-name", INPUT)?;
    let email: HtmlInputElement = page.get("user-email", INPUT)?;
    let result = page.element("user-result")?;
    let current: Rc<RefCell<Option<User>>> = Rc::default();
    page.on_click("create-user", {
        let (current, result) = (Rc::clone(&current), result.clone());
        move || {
            let user = User::new(1, name.value(), email.value());
            show(&result, &described(&user));
            *current.borrow_mut() = Some(user);
        }
    })?;
    page.on_click("toggle-active", move || {
        if let Some(user) = current.borrow_mut().as_mut() {
            if user.is_active() {
                user.deactivate();
            } else {
                user.active = true;
            }
            show(&result, &described(user));
        }
    })
}

fn described(user: &User) -> String {
    format!("{} - active: {}", user.display_name(), user.is_active())
}

fn counter(page: &Page) -> Result<(), PageError> {
    let counter = Rc::new(RefCell::new(Counter::new()));
    let result = page.element("counter-result")?;
    let actions: [(&str, CounterAction); 4] = [
        ("counter-increment", Counter::increment),
        ("counter-decrement", Counter::decrement),
        ("counter-add-5", |counter| counter.add(5)),
        ("counter-reset", Counter::reset),
    ];
    for (id, action) in actions {
        let (counter, result) = (Rc::clone(&counter), result.clone());
        page.on_click(id, move || {
            let mut counter = counter.borrow_mut();
            action(&mut counter);
            show(&result, &format!("Counter: {}", counter.get()));
        })?;
    }
    Ok(())
}

fn math(page: &Page) -> Result<(), PageError> {
    let first: HtmlInputElement = page.get("num-a", INPUT)?;
    let second: HtmlInputElement = page.get("num-b", INPUT)?;
    let result = page.element("math-result")?;
    let operations: [(&str, Operation); 2] = [("calc-add", add), ("calc-multiply", multiply)];
    for (id, operation) in operations {
        let (first, second, result) = (first.clone(), second.clone(), result.clone());
        page.on_click(id, move || {
            let parsed = (
                first.value().trim().parse::<i32>(),
                second.value().trim().parse::<i32>(),
            );
            let text = match parsed {
                (Ok(left), Ok(right)) => format!("Result: {}", operation(left, right)),
                (Err(error), _) | (_, Err(error)) => format!("Result: {error}"),
            };
            show(&result, &text);
        })?;
    }

    let number: HtmlInputElement = page.get("factorial-input", INPUT)?;
    let result = page.element("factorial-result")?;
    page.on_click("calc-factorial", {
        let (number, result) = (number.clone(), result.clone());
        move || {
            let text = match number.value().trim().parse::<u32>() {
                Ok(value) => match checked_factorial(value) {
                    Some(product) => format!("Result: {product}"),
                    None => format!("Result: {value}! does not fit a u32"),
                },
                Err(error) => format!("Result: {error}"),
            };
            show(&result, &text);
        }
    })?;
    page.on_click("check-even", move || {
        let text = match number.value().trim().parse::<i32>() {
            Ok(value) if is_even(value) => "Result: Yes, even".to_string(),
            Ok(_) => "Result: No, odd".to_string(),
            Err(error) => format!("Result: {error}"),
        };
        show(&result, &text);
    })
}

fn greeting(page: &Page) -> Result<(), PageError> {
    let name: HtmlInputElement = page.get("greet-name", INPUT)?;
    let result = page.element("greet-result")?;
    page.on_click("greet-btn", move || show(&result, &greet(&name.value())))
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
