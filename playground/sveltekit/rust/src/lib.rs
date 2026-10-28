//! A widget a Svelte component mounts: Rust builds its elements inside the component's own,
//! listens to them through `rydshift::web`, and takes them down when the component goes.

use std::cell::Cell;
use std::fmt;
use std::rc::Rc;

use rydshift::web::Error;
use rydshift::web::events::EventListener;
use rydshift::web::host::Interface;
use rydshift::web::sys::{Document, Element, HtmlInputElement};

/// A tally of clicks, under a label the reader names.
pub struct Tally {
    root: Element,
    listeners: Vec<EventListener>,
}

impl Tally {
    /// Builds the tally inside `root`. What cannot be built is written into `root` in its place.
    pub fn mount(root: &Element) -> Tally {
        let listeners = match build(root) {
            Ok(listeners) => listeners,
            Err(failure) => {
                root.set_text_content(Some(&format!("The tally could not be built: {failure}")));
                Vec::new()
            }
        };
        Tally {
            root: root.clone(),
            listeners,
        }
    }

    /// Stops listening, and removes what `mount` built.
    pub fn unmount(self) {
        // Dropping a listener removes it from its element.
        drop(self.listeners);
        self.root.set_text_content(None);
    }
}

/// Why a tally could not be built.
enum Failure {
    /// The root is in no document to make elements of.
    Detached,
    /// The element made for the label is not an input.
    NotAnInput,
    Platform(Error),
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        Failure::Platform(error)
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Failure::Detached => formatter.write_str("its root is in no document"),
            Failure::NotAnInput => formatter.write_str("an <input> was not an input"),
            Failure::Platform(error) => write!(formatter, "{error}"),
        }
    }
}

fn build(root: &Element) -> Result<Vec<EventListener>, Failure> {
    let document = root.owner_document().ok_or(Failure::Detached)?;
    let label = labelled(&document)?;
    let button = made(&document, "button")?;
    button.set_text_content(Some("Count"));
    let output = made(&document, "output")?;
    let parts: [&Element; 3] = [&label, &button, &output];
    for part in parts {
        root.append_child(part).map_err(Error::from)?;
    }

    let count = Rc::new(Cell::new(0_u32));
    let render = Rc::new({
        let (label, count) = (label.clone(), Rc::clone(&count));
        move || output.set_text_content(Some(&format!("{}: {}", label.value(), count.get())))
    });
    render();
    let clicked = EventListener::new(&button, "click", {
        let render = Rc::clone(&render);
        move |_event| {
            count.set(count.get() + 1);
            render();
        }
    });
    let renamed = EventListener::new(&label, "input", move |_event| render());
    Ok(vec![clicked, renamed])
}

/// The input the reader names what is counted in.
fn labelled(document: &Document) -> Result<HtmlInputElement, Failure> {
    let label = made(document, "input")?
        .dyn_into::<HtmlInputElement>()
        .map_err(|_element| Failure::NotAnInput)?;
    label.set_value("Clicks");
    label
        .set_attribute("aria-label", "What is counted".into())
        .map_err(Error::from)?;
    Ok(label)
}

fn made(document: &Document, name: &str) -> Result<Element, Failure> {
    Ok(document.create_element(name).map_err(Error::from)?)
}
