//! Listening to events, gloo-style: a listener is removed when its guard is dropped.
//!
//! Each event type has a trait in `sys` whose method listens to it, typed by the interface of
//! the events it is dispatched as: `button.on_click(|event: MouseEvent| ..)` (`sys::OnClick`).

use crate::web::host::Interface;
use crate::web::host::JsFunction;
use crate::web::sys::{Event, EventTarget};

/// A listener of one kind of event on a target. Dropping it removes it and drops its closure;
/// `forget` keeps it for as long as the page lives.
pub struct EventListener {
    target: EventTarget,
    kind: String,
    function: Option<JsFunction>,
}

impl EventListener {
    /// Listens to events of `kind` on `target`, calling `callback` with each.
    pub fn new(
        target: &EventTarget,
        kind: &str,
        callback: impl FnMut(Event) + 'static,
    ) -> EventListener {
        let closure: Box<dyn FnMut(Event)> = Box::new(callback);
        let function = JsFunction::wrap(target, closure);
        target.add_event_listener(kind, Some(&function));
        EventListener {
            target: target.clone(),
            kind: kind.to_string(),
            function: Some(function),
        }
    }

    /// Listens to events of `kind` on `target`, each as the interface `E` that its kind is
    /// dispatched as. One the platform dispatches as another is reported, since nothing that
    /// takes an `E` can be handed it.
    pub fn typed<E: Interface>(
        target: &EventTarget,
        kind: &str,
        mut callback: impl FnMut(E) + 'static,
    ) -> EventListener {
        let name = kind.to_string();
        EventListener::new(target, kind, move |event| match event.dyn_into::<E>() {
            Ok(typed) => callback(typed),
            Err(_untyped) => {
                if let Some(scope) = crate::web::global() {
                    let message = format!(
                        "rydshift::web: a `{name}` event is not of the interface its listener takes"
                    );
                    crate::web::console::error(&scope, &message);
                }
            }
        })
    }

    /// Keeps the listener for as long as the page lives: nothing removes it, and its closure is
    /// never dropped.
    pub fn forget(mut self) {
        self.function = None;
    }
}

impl Drop for EventListener {
    fn drop(&mut self) {
        if let Some(function) = self.function.take() {
            self.target
                .remove_event_listener(&self.kind, Some(&function));
            function.revoke();
        }
    }
}
