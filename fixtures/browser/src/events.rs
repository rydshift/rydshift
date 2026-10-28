//! Listening to events: the kinds of event a listener is handed, options, dispatching one.

use std::cell::Cell;
use std::rc::Rc;

use rydshift::web::Error;
use rydshift::web::events::EventListener;
use rydshift::web::host::{Interface, JsFunction};
use rydshift::web::sys::{
    AddEventListenerOptions, AddEventListenerOptionsOrBoolean, CustomEvent, CustomEventInit,
    Element, KeyboardEvent, MouseEvent, Window,
};

/// Counts clicks with the pointer's position, and stops at the first key.
pub fn track(element: &Element, last: Rc<Cell<(i32, i32)>>) -> (EventListener, EventListener) {
    let clicks = EventListener::new(element, "click", move |event| {
        if let Ok(mouse) = event.dyn_into::<MouseEvent>() {
            last.set((mouse.client_x(), mouse.client_y()));
        }
    });
    let keys = EventListener::new(element, "keydown", |event| {
        if let Ok(key) = event.clone().dyn_into::<KeyboardEvent>()
            && key.key() == "Escape"
        {
            event.prevent_default();
        }
    });
    (clicks, keys)
}

/// A listener handed options, once and passive, on the window.
pub fn once(window: &Window, function: &JsFunction) {
    let options = AddEventListenerOptions {
        once: Some(true),
        passive: Some(true),
        ..AddEventListenerOptions::default()
    };
    window.add_event_listener_with_options(
        "resize",
        Some(function),
        AddEventListenerOptionsOrBoolean::from(options),
    );
}

/// Dispatches an event of the page's own on `element`.
pub fn announce(window: &Window, element: &Element) -> Result<bool, Error> {
    let init = CustomEventInit {
        bubbles: Some(true),
        ..CustomEventInit::default()
    };
    let event = CustomEvent::new_with_event_init_dict(window.as_global(), "announce", &init)?;
    Ok(element.dispatch_event(&event)?)
}
