// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Event {
    /// `Event.timeStamp`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "timeStamp"))]
    pub fn time_stamp(&self) -> f64 {
        match self.absent {}
    }

    /// `Event.initEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.initEvent`).
    #[cfg_attr(rydshift, rydshift::host(method = "initEvent"))]
    pub fn init_event(&self, feature: crate::features::EventInitEvent, type_: &str) {
        let _ = (feature, type_);
        match self.absent {}
    }

    /// `Event.initEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.initEvent`).
    #[cfg_attr(rydshift, rydshift::host(method = "initEvent"))]
    pub fn init_event_with_bubbles(
        &self,
        feature: crate::features::EventInitEvent,
        type_: &str,
        bubbles: bool,
    ) {
        let _ = (feature, type_, bubbles);
        match self.absent {}
    }

    /// `Event.initEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Event.initEvent`).
    #[cfg_attr(rydshift, rydshift::host(method = "initEvent"))]
    pub fn init_event_with_bubbles_and_cancelable(
        &self,
        feature: crate::features::EventInitEvent,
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
#[cfg_attr(rydshift, rydshift::host(interface = "CustomEvent"))]
pub struct CustomEvent {
    pub(in crate::sys) parent: Event,
}

impl std::ops::Deref for CustomEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for CustomEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CustomEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CustomEvent {}

impl Handle for CustomEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CustomEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CustomEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CustomEvent {
    /// `new CustomEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "CustomEvent", throws))]
    pub fn new(scope: &Global, type_: &str) -> Result<CustomEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new CustomEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "CustomEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Global,
        type_: &str,
        event_init_dict: &CustomEventInit,
    ) -> Result<CustomEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `CustomEvent.detail`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "detail"))]
    pub fn detail(&self) -> JsValue {
        match self.absent {}
    }

    /// `CustomEvent.initCustomEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CustomEvent.initCustomEvent`).
    #[cfg_attr(rydshift, rydshift::host(method = "initCustomEvent"))]
    pub fn init_custom_event(&self, type_: &str) {
        let _ = type_;
        match self.absent {}
    }

    /// `CustomEvent.initCustomEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CustomEvent.initCustomEvent`).
    #[cfg_attr(rydshift, rydshift::host(method = "initCustomEvent"))]
    pub fn init_custom_event_with_bubbles(&self, type_: &str, bubbles: bool) {
        let _ = (type_, bubbles);
        match self.absent {}
    }

    /// `CustomEvent.initCustomEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CustomEvent.initCustomEvent`).
    #[cfg_attr(rydshift, rydshift::host(method = "initCustomEvent"))]
    pub fn init_custom_event_with_bubbles_and_cancelable(
        &self,
        type_: &str,
        bubbles: bool,
        cancelable: bool,
    ) {
        let _ = (type_, bubbles, cancelable);
        match self.absent {}
    }

    /// `CustomEvent.initCustomEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CustomEvent.initCustomEvent`).
    #[cfg_attr(rydshift, rydshift::host(method = "initCustomEvent"))]
    pub fn init_custom_event_with_bubbles_and_cancelable_and_detail(
        &self,
        type_: &str,
        bubbles: bool,
        cancelable: bool,
        detail: &JsValue,
    ) {
        let _ = (type_, bubbles, cancelable, detail);
        match self.absent {}
    }
}
