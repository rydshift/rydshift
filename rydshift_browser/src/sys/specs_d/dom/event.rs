// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `Event`: [MDN](https://developer.mozilla.org/docs/Web/API/Event).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "Event"))]
pub struct Event {
    pub(in crate::sys) absent: Absent,
}

impl Clone for Event {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Event {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Event {}

impl Handle for Event {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Event {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Event"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Event {
    /// `new Event(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "Event", throws))]
    pub fn new(scope: &Global, type_: &str) -> Result<Event, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new Event(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "Event", throws))]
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
    #[cfg_attr(rydshift, rydshift::host(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `Event.target`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "target"))]
    pub fn target(&self) -> Option<EventTarget> {
        match self.absent {}
    }

    /// `Event.srcElement`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.srcElement`).
    #[cfg_attr(rydshift, rydshift::host(getter = "srcElement"))]
    pub fn src_element(&self, feature: crate::features::EventSrcElement) -> Option<EventTarget> {
        let _ = feature;
        match self.absent {}
    }

    /// `Event.currentTarget`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "currentTarget"))]
    pub fn current_target(&self) -> Option<EventTarget> {
        match self.absent {}
    }

    /// `Event.composedPath`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "composedPath"))]
    pub fn composed_path(&self) -> Vec<EventTarget> {
        match self.absent {}
    }

    /// `Event.eventPhase`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "eventPhase"))]
    pub fn event_phase(&self) -> u16 {
        match self.absent {}
    }

    /// `Event.stopPropagation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "stopPropagation"))]
    pub fn stop_propagation(&self) {
        match self.absent {}
    }

    /// `Event.cancelBubble`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.cancelBubble`).
    #[cfg_attr(rydshift, rydshift::host(getter = "cancelBubble"))]
    pub fn cancel_bubble(&self, feature: crate::features::EventCancelBubble) -> bool {
        let _ = feature;
        match self.absent {}
    }
}

impl Event {
    /// `Event.cancelBubble`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.cancelBubble`).
    #[cfg_attr(rydshift, rydshift::host(setter = "cancelBubble"))]
    pub fn set_cancel_bubble(&self, feature: crate::features::EventCancelBubble, value: bool) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Event.stopImmediatePropagation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "stopImmediatePropagation"))]
    pub fn stop_immediate_propagation(&self) {
        match self.absent {}
    }

    /// `Event.bubbles`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "bubbles"))]
    pub fn bubbles(&self) -> bool {
        match self.absent {}
    }

    /// `Event.cancelable`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "cancelable"))]
    pub fn cancelable(&self) -> bool {
        match self.absent {}
    }

    /// `Event.returnValue`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.returnValue`).
    #[cfg_attr(rydshift, rydshift::host(getter = "returnValue"))]
    pub fn return_value(&self, feature: crate::features::EventReturnValue) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `Event.returnValue`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.returnValue`).
    #[cfg_attr(rydshift, rydshift::host(setter = "returnValue"))]
    pub fn set_return_value(&self, feature: crate::features::EventReturnValue, value: bool) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Event.preventDefault`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "preventDefault"))]
    pub fn prevent_default(&self) {
        match self.absent {}
    }

    /// `Event.defaultPrevented`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "defaultPrevented"))]
    pub fn default_prevented(&self) -> bool {
        match self.absent {}
    }

    /// `Event.composed`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "composed"))]
    pub fn composed(&self) -> bool {
        match self.absent {}
    }

    /// `Event.isTrusted`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "isTrusted"))]
    pub fn is_trusted(&self) -> bool {
        match self.absent {}
    }
}
