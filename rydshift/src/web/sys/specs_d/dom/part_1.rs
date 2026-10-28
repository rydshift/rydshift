// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Event {
    /// `Event.cancelBubble`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.cancelBubble`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "cancelBubble"))]
    pub fn set_cancel_bubble(
        &self,
        feature: crate::web::sys::features::EventCancelBubble,
        value: bool,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Event.stopImmediatePropagation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "stopImmediatePropagation"))]
    pub fn stop_immediate_propagation(&self) {
        match self.absent {}
    }

    /// `Event.bubbles`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "bubbles"))]
    pub fn bubbles(&self) -> bool {
        match self.absent {}
    }

    /// `Event.cancelable`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "cancelable"))]
    pub fn cancelable(&self) -> bool {
        match self.absent {}
    }

    /// `Event.returnValue`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.returnValue`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "returnValue"))]
    pub fn return_value(&self, feature: crate::web::sys::features::EventReturnValue) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `Event.returnValue`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.returnValue`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "returnValue"))]
    pub fn set_return_value(
        &self,
        feature: crate::web::sys::features::EventReturnValue,
        value: bool,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Event.preventDefault`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "preventDefault"))]
    pub fn prevent_default(&self) {
        match self.absent {}
    }

    /// `Event.defaultPrevented`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "defaultPrevented"))]
    pub fn default_prevented(&self) -> bool {
        match self.absent {}
    }

    /// `Event.composed`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "composed"))]
    pub fn composed(&self) -> bool {
        match self.absent {}
    }

    /// `Event.isTrusted`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "isTrusted"))]
    pub fn is_trusted(&self) -> bool {
        match self.absent {}
    }
}

impl Event {
    /// `Event.timeStamp`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "timeStamp"))]
    pub fn time_stamp(&self) -> f64 {
        match self.absent {}
    }

    /// `Event.initEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.initEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initEvent"))]
    pub fn init_event(&self, feature: crate::web::sys::features::EventInitEvent, type_: &str) {
        let _ = (feature, type_);
        match self.absent {}
    }

    /// `Event.initEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.initEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initEvent"))]
    pub fn init_event_with_bubbles(
        &self,
        feature: crate::web::sys::features::EventInitEvent,
        type_: &str,
        bubbles: bool,
    ) {
        let _ = (feature, type_, bubbles);
        match self.absent {}
    }

    /// `Event.initEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.initEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initEvent"))]
    pub fn init_event_with_bubbles_and_cancelable(
        &self,
        feature: crate::web::sys::features::EventInitEvent,
        type_: &str,
        bubbles: bool,
        cancelable: bool,
    ) {
        let _ = (feature, type_, bubbles, cancelable);
        match self.absent {}
    }
}

impl Event {
    /// `Event.NONE`.
    pub const NONE: u16 = 0;

    /// `Event.CAPTURING_PHASE`.
    pub const CAPTURING_PHASE: u16 = 1;

    /// `Event.AT_TARGET`.
    pub const AT_TARGET: u16 = 2;

    /// `Event.BUBBLING_PHASE`.
    pub const BUBBLING_PHASE: u16 = 3;
}

/// `CustomEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/CustomEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CustomEvent"))]
pub struct CustomEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for CustomEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for CustomEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CustomEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CustomEvent {}

impl Handle for CustomEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CustomEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CustomEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
