// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `Event`: [MDN](https://developer.mozilla.org/docs/Web/API/Event).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Event"))]
pub struct Event {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Event {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Event {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Event {}

impl Handle for Event {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Event {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Event"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Event {
    /// `new Event(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Event", throws))]
    pub fn new(scope: &Global, type_: &str) -> Result<Event, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new Event(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Event", throws))]
    pub fn new_with_event_init_dict(
        scope: &Global,
        type_: &str,
        event_init_dict: &EventInit,
    ) -> Result<Event, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `Event.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `Event.target`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "target"))]
    pub fn target(&self) -> Option<EventTarget> {
        match self.absent {}
    }

    /// `Event.srcElement`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.srcElement`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "srcElement"))]
    pub fn src_element(
        &self,
        feature: crate::web::sys::features::EventSrcElement,
    ) -> Option<EventTarget> {
        let _ = feature;
        match self.absent {}
    }

    /// `Event.currentTarget`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "currentTarget"))]
    pub fn current_target(&self) -> Option<EventTarget> {
        match self.absent {}
    }

    /// `Event.composedPath`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "composedPath"))]
    pub fn composed_path(&self) -> Vec<EventTarget> {
        match self.absent {}
    }

    /// `Event.eventPhase`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "eventPhase"))]
    pub fn event_phase(&self) -> u16 {
        match self.absent {}
    }

    /// `Event.stopPropagation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "stopPropagation"))]
    pub fn stop_propagation(&self) {
        match self.absent {}
    }

    /// `Event.cancelBubble`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.cancelBubble`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "cancelBubble"))]
    pub fn cancel_bubble(&self, feature: crate::web::sys::features::EventCancelBubble) -> bool {
        let _ = feature;
        match self.absent {}
    }
}
