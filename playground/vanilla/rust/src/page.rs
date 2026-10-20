//! The page the playground drives: its scope, its window and document, and its elements by id.

use std::fmt;

use rydshift_browser::Interface;
use rydshift_browser::events::EventListener;
use rydshift_browser::sys::{Document, Element, Global, Window};

pub struct Page {
    pub window: Window,
    pub document: Document,
}

/// What the page lacks that the program needs of it.
#[derive(Debug)]
pub enum PageError {
    /// No element has the id.
    Missing(String),
    /// The element with the id is not of the interface the program needs.
    WrongKind { id: String, wanted: &'static str },
}

impl fmt::Display for PageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PageError::Missing(id) => write!(formatter, "the page has no element `#{id}`"),
            PageError::WrongKind { id, wanted } => {
                write!(formatter, "the element `#{id}` is not {wanted}")
            }
        }
    }
}

impl Page {
    /// The page the program runs in, if it runs in a window.
    pub fn find() -> Option<Page> {
        let window = rydshift_browser::window()?;
        let document = window.document();
        Some(Page { window, document })
    }

    /// The window, as the global scope timers and tasks run in.
    pub fn scope(&self) -> &Global {
        self.window.as_global()
    }

    /// The element `#id`.
    pub fn element(&self, id: &str) -> Result<Element, PageError> {
        self.document
            .get_element_by_id(id)
            .ok_or_else(|| PageError::Missing(id.to_string()))
    }

    /// The element `#id`, as the interface `T`.
    pub fn get<T: Interface>(&self, id: &str, wanted: &'static str) -> Result<T, PageError> {
        self.element(id)?
            .dyn_into::<T>()
            .map_err(|_element| PageError::WrongKind {
                id: id.to_string(),
                wanted,
            })
    }

    /// Calls `handler` on every click of `#id`, for as long as the page lives.
    pub fn on_click(&self, id: &str, mut handler: impl FnMut() + 'static) -> Result<(), PageError> {
        let element = self.element(id)?;
        EventListener::new(&element, "click", move |_event| handler()).forget();
        Ok(())
    }
}

/// Makes `text` the whole content of `element`.
pub fn show(element: &Element, text: &str) {
    element.set_text_content(Some(text));
}
