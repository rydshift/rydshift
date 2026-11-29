//! The Browser card: what a program does with the platform through `rydshift::web`, each
//! shown on the page.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use rydshift::web::events::EventListener;
use rydshift::web::host::Detected;
use rydshift::web::sys::features;
use rydshift::web::sys::{
    DocumentCreateElementError, EyeDropper, Global, HtmlButtonElement, HtmlInputElement, ShareData,
};
use rydshift::web::timers::Timeout;
use rydshift::web::{Error, net, storage, task};

use crate::page::{Page, PageError, show};

/// The key the note is stored under.
const NOTE: &str = "rydshift-testground-note";

const BUTTON: &str = "a <button>";
const INPUT: &str = "an <input>";

pub fn wire(page: &Page) -> Result<(), PageError> {
    listener(page)?;
    timer(page)?;
    fetching(page)?;
    note(page)?;
    elements(page)?;
    eye_dropper(page)?;
    sharing(page)?;
    options(page)?;
    page.on_click("panic-button", || panic!("the panic button was pressed"))
}

/// A listener that counts clicks until its guard is dropped.
fn listener(page: &Page) -> Result<(), PageError> {
    let ping = page.element("ping")?;
    let result = page.element("ping-result")?;
    let status = page.element("ping-status")?;
    let pings = Rc::new(Cell::new(0_u32));
    let listening = EventListener::new(&ping, "click", move |_event| {
        pings.set(pings.get() + 1);
        show(&result, &format!("Pings: {}", pings.get()));
    });
    let listening = RefCell::new(Some(listening));
    page.on_click("ping-detach", move || {
        // Dropping the guard removes the listener from the button.
        if let Some(guard) = listening.borrow_mut().take() {
            drop(guard);
            show(&status, "Listener removed");
        }
    })
}

/// A timeout, cancelled by dropping its guard.
fn timer(page: &Page) -> Result<(), PageError> {
    let result = page.element("timer-result")?;
    let pending: Rc<RefCell<Option<Timeout>>> = Rc::default();
    page.on_click("timer-start", {
        let (scope, result, pending) = (page.scope().clone(), result.clone(), Rc::clone(&pending));
        move || {
            let fired = result.clone();
            match Timeout::new(&scope, 200, move || show(&fired, "Timer: fired")) {
                Ok(timeout) => {
                    show(&result, "Timer: waiting");
                    *pending.borrow_mut() = Some(timeout);
                }
                Err(error) => show(&result, &format!("Timer: {error}")),
            }
        }
    })?;
    page.on_click("timer-cancel", move || {
        if let Some(timeout) = pending.borrow_mut().take() {
            drop(timeout);
            show(&result, "Timer: cancelled");
        }
    })
}

/// `fetch`, awaited in a task on the window's event loop.
fn fetching(page: &Page) -> Result<(), PageError> {
    let result = page.element("fetch-result")?;
    let scope = page.scope().clone();
    page.on_click("fetch-run", move || {
        show(&result, "Fetching");
        let (task_scope, result) = (scope.clone(), result.clone());
        task::spawn_local(&scope, async move {
            let text = match fetched(&task_scope).await {
                Ok(text) => text,
                Err(error) => format!("Fetch failed: {error}"),
            };
            show(&result, &text);
        });
    })
}

async fn fetched(scope: &Global) -> Result<String, Error> {
    let response = net::get(scope, "/api/test").await?;
    let status = response.status();
    let body = response.text().await?;
    Ok(format!("Fetched {status}: {body}"))
}

/// A note kept in `localStorage`, which a reload shows again.
fn note(page: &Page) -> Result<(), PageError> {
    let input: HtmlInputElement = page.get("note", INPUT)?;
    let result = page.element("note-result")?;
    let store = match storage::local(&page.window) {
        Ok(store) => store,
        Err(error) => {
            show(&result, &format!("No storage: {}", Error::from(error)));
            return Ok(());
        }
    };
    show(&result, &saved(store.get_item(NOTE)));
    page.on_click("note-save", {
        let (store, result) = (store.clone(), result.clone());
        move || {
            let note = input.value();
            let text = match store.set_item(NOTE, &note) {
                Ok(()) => saved(Some(note)),
                Err(error) => format!("Not saved: {}", Error::from(error)),
            };
            show(&result, &text);
        }
    })?;
    page.on_click("note-clear", move || {
        store.remove_item(NOTE);
        show(&result, &saved(None));
    })
}

fn saved(note: Option<String>) -> String {
    match note {
        Some(note) => format!("Saved: {note}"),
        None => "Saved: nothing".to_string(),
    }
}

/// Elements made by name, which the platform refuses for a name no element can have.
fn elements(page: &Page) -> Result<(), PageError> {
    let name: HtmlInputElement = page.get("tag-name", INPUT)?;
    let list = page.element("tag-list")?;
    let result = page.element("tag-result")?;
    let document = page.document.clone();
    page.on_click("tag-create", move || {
        let name = name.value();
        let text = match document.create_element(&name) {
            Ok(element) => {
                element.set_text_content(Some(&format!("A <{name}> made by Rust")));
                match list.append_child(&element) {
                    Ok(_) => format!("Created <{name}>"),
                    Err(error) => format!("Error: {}", Error::from(error)),
                }
            }
            Err(DocumentCreateElementError::InvalidCharacter(exception)) => {
                format!("Error: {} is not an element's name", exception.name())
            }
            Err(DocumentCreateElementError::NotSupported(exception)) => {
                format!("Error: {}", exception.name())
            }
        };
        show(&result, &text);
    })
}

/// The eyedropper, which only some engines ship: its button works where it is detected.
fn eye_dropper(page: &Page) -> Result<(), PageError> {
    let result = page.element("eye-dropper-result")?;
    let button: HtmlButtonElement = page.get("pick-color", BUTTON)?;
    let Some(feature) = features::EyeDropper::detect(&page.window) else {
        button.set_disabled(true);
        show(&result, "EyeDropper: missing");
        return Ok(());
    };
    show(&result, "EyeDropper: available");
    let picker = EyeDropper::new(&page.window, feature);
    let scope = page.scope().clone();
    page.on_click("pick-color", move || {
        let (picker, result) = (picker.clone(), result.clone());
        task::spawn_local(&scope, async move {
            let text = match picker.open().await {
                Ok(color) => format!("Picked {}", color.s_rgb_hex.unwrap_or_default()),
                Err(error) => format!("EyeDropper: {}", Error::from(error)),
            };
            show(&result, &text);
        });
    })
}

/// Web Share, which some engines ship only on some platforms.
fn sharing(page: &Page) -> Result<(), PageError> {
    let result = page.element("share-result")?;
    let button: HtmlButtonElement = page.get("share", BUTTON)?;
    let Some(feature) = features::NavigatorShare::detect(&page.window) else {
        button.set_disabled(true);
        show(&result, "Web Share: missing");
        return Ok(());
    };
    show(&result, "Web Share: available");
    let navigator = page.window.navigator();
    // Text in what is shared is a member only some engines read: it is shared where detected.
    let texts = features::ShareDataText::detect(&navigator);
    let scope = page.scope().clone();
    page.on_click("share", move || {
        let data = ShareData {
            title: Some("Rydshift".to_string()),
            text: texts
                .map(|feature| Detected::new(feature, "Rust, running as TypeScript".to_string())),
            ..ShareData::default()
        };
        let (shared, result) = (navigator.share_with_data(feature, &data), result.clone());
        task::spawn_local(&scope, async move {
            let text = match shared.await {
                Ok(()) => "Shared".to_string(),
                Err(error) => format!("Not shared: {}", Error::from(error)),
            };
            show(&result, &text);
        });
    })
}

/// Options of operations that only some engines read, each detected by calling the operation
/// and stopping it before it runs: detecting them makes no style sheet and starts no animation.
fn options(page: &Page) -> Result<(), PageError> {
    let result = page.element("options-result")?;
    let target = page.element("options-target")?;
    let taken = |detected: bool| if detected { "taken" } else { "not taken" };
    let base_url = features::CssStyleSheetInitBaseUrl::detect(&page.window).is_some();
    let range_start = features::KeyframeAnimationOptionsRangeStart::detect(&target).is_some();
    let animations = match target.get_animations() {
        Ok(animations) => animations.len().to_string(),
        Err(error) => format!("{}", Error::from(error)),
    };
    show(
        &result,
        &format!(
            "baseURL: {}, rangeStart: {}, animations: {animations}",
            taken(base_url),
            taken(range_start)
        ),
    );
    Ok(())
}
