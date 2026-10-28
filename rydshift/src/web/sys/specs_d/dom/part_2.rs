// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CustomEvent {
    /// `new CustomEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CustomEvent", throws))]
    pub fn new(scope: &Global, type_: &str) -> Result<CustomEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new CustomEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CustomEvent", throws))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "detail"))]
    pub fn detail(&self) -> JsValue {
        match self.absent {}
    }

    /// `CustomEvent.initCustomEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CustomEvent.initCustomEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initCustomEvent"))]
    pub fn init_custom_event(&self, type_: &str) {
        let _ = type_;
        match self.absent {}
    }

    /// `CustomEvent.initCustomEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CustomEvent.initCustomEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initCustomEvent"))]
    pub fn init_custom_event_with_bubbles(&self, type_: &str, bubbles: bool) {
        let _ = (type_, bubbles);
        match self.absent {}
    }

    /// `CustomEvent.initCustomEvent`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CustomEvent.initCustomEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initCustomEvent"))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initCustomEvent"))]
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

/// `EventTarget`: [MDN](https://developer.mozilla.org/docs/Web/API/EventTarget).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "EventTarget"))]
pub struct EventTarget {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for EventTarget {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for EventTarget {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for EventTarget {}

impl Handle for EventTarget {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for EventTarget {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "EventTarget"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl EventTarget {
    /// `new EventTarget(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "EventTarget", throws))]
    pub fn new(scope: &Global) -> Result<EventTarget, JsError> {
        match scope.absent {}
    }

    /// `EventTarget.addEventListener`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "addEventListener"))]
    pub fn add_event_listener(&self, type_: &str, callback: Option<&JsFunction>) {
        let _ = (type_, callback);
        match self.absent {}
    }

    /// `EventTarget.addEventListener`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "addEventListener"))]
    pub fn add_event_listener_with_options(
        &self,
        type_: &str,
        callback: Option<&JsFunction>,
        options: AddEventListenerOptionsOrBoolean,
    ) {
        let _ = (type_, callback, options);
        match self.absent {}
    }

    /// `EventTarget.removeEventListener`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeEventListener"))]
    pub fn remove_event_listener(&self, type_: &str, callback: Option<&JsFunction>) {
        let _ = (type_, callback);
        match self.absent {}
    }

    /// `EventTarget.removeEventListener`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeEventListener"))]
    pub fn remove_event_listener_with_options(
        &self,
        type_: &str,
        callback: Option<&JsFunction>,
        options: EventListenerOptionsOrBoolean,
    ) {
        let _ = (type_, callback, options);
        match self.absent {}
    }

    /// `EventTarget.dispatchEvent`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "dispatchEvent", throws))]
    pub fn dispatch_event(&self, event: &Event) -> Result<bool, InvalidStateError> {
        let _ = event;
        match self.absent {}
    }
}
