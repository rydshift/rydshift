// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HashChangeEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/HashChangeEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HashChangeEvent"))]
pub struct HashChangeEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for HashChangeEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for HashChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HashChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HashChangeEvent {}

impl Handle for HashChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HashChangeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HashChangeEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HashChangeEvent {
    /// `new HashChangeEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "HashChangeEvent", throws))]
    pub fn new(scope: &Window, type_: &str) -> Result<HashChangeEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new HashChangeEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "HashChangeEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &HashChangeEventInit,
    ) -> Result<HashChangeEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `HashChangeEvent.oldURL`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oldURL"))]
    pub fn old_url(&self) -> String {
        match self.absent {}
    }

    /// `HashChangeEvent.newURL`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "newURL"))]
    pub fn new_url(&self) -> String {
        match self.absent {}
    }
}

/// `PageSwapEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/PageSwapEvent).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PageSwapEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PageSwapEvent"))]
pub struct PageSwapEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for PageSwapEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for PageSwapEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PageSwapEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PageSwapEvent {}

impl Handle for PageSwapEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PageSwapEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PageSwapEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PageSwapEvent {
    /// `new PageSwapEvent(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PageSwapEvent.PageSwapEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "PageSwapEvent"))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::PageSwapEvent,
        type_: &str,
    ) -> PageSwapEvent {
        let _ = (feature, type_);
        match scope.absent {}
    }

    /// `new PageSwapEvent(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PageSwapEvent.PageSwapEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "PageSwapEvent"))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        feature: crate::web::sys::features::PageSwapEvent,
        type_: &str,
        event_init_dict: &PageSwapEventInit,
    ) -> PageSwapEvent {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `PageSwapEvent.activation`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PageSwapEvent.activation`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "activation"))]
    pub fn activation(&self) -> JsValue {
        match self.absent {}
    }

    /// `PageSwapEvent.viewTransition`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PageSwapEvent.viewTransition`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "viewTransition"))]
    pub fn view_transition(
        &self,
        feature: crate::web::sys::features::PageSwapEventViewTransition,
    ) -> Option<ViewTransition> {
        let _ = feature;
        match self.absent {}
    }
}
