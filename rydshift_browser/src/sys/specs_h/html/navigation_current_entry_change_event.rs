// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `NavigationCurrentEntryChangeEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/NavigationCurrentEntryChangeEvent).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationCurrentEntryChangeEvent`).
#[cfg_attr(
    rydshift,
    rydshift::host(interface = "NavigationCurrentEntryChangeEvent")
)]
pub struct NavigationCurrentEntryChangeEvent {
    pub(in crate::sys) parent: Event,
}

impl std::ops::Deref for NavigationCurrentEntryChangeEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for NavigationCurrentEntryChangeEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for NavigationCurrentEntryChangeEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for NavigationCurrentEntryChangeEvent {}

impl Handle for NavigationCurrentEntryChangeEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for NavigationCurrentEntryChangeEvent {
    #[cfg_attr(
        rydshift,
        rydshift::host(instance_of = "NavigationCurrentEntryChangeEvent")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl NavigationCurrentEntryChangeEvent {
    /// `new NavigationCurrentEntryChangeEvent(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationCurrentEntryChangeEvent.NavigationCurrentEntryChangeEvent`).
    #[cfg_attr(
        rydshift,
        rydshift::host(constructor = "NavigationCurrentEntryChangeEvent", throws)
    )]
    pub fn new(
        scope: &Window,
        feature: crate::features::NavigationCurrentEntryChangeEvent,
        type_: &str,
        event_init_dict: &NavigationCurrentEntryChangeEventInit,
    ) -> Result<NavigationCurrentEntryChangeEvent, JsError> {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `NavigationCurrentEntryChangeEvent.navigationType`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationCurrentEntryChangeEvent.navigationType`).
    #[cfg_attr(rydshift, rydshift::host(getter = "navigationType"))]
    pub fn navigation_type(&self) -> Option<NavigationType> {
        match self.absent {}
    }

    /// `NavigationCurrentEntryChangeEvent.from`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationCurrentEntryChangeEvent.from`).
    #[cfg_attr(rydshift, rydshift::host(getter = "from"))]
    pub fn from(&self) -> NavigationHistoryEntry {
        match self.absent {}
    }
}

/// `PopStateEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/PopStateEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "PopStateEvent"))]
pub struct PopStateEvent {
    pub(in crate::sys) parent: Event,
}

impl std::ops::Deref for PopStateEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for PopStateEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PopStateEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PopStateEvent {}

impl Handle for PopStateEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PopStateEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "PopStateEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PopStateEvent {
    /// `new PopStateEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "PopStateEvent", throws))]
    pub fn new(scope: &Window, type_: &str) -> Result<PopStateEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new PopStateEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "PopStateEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &PopStateEventInit,
    ) -> Result<PopStateEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `PopStateEvent.state`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "state"))]
    pub fn state(&self) -> JsValue {
        match self.absent {}
    }

    /// `PopStateEvent.hasUAVisualTransition`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PopStateEvent.hasUAVisualTransition`).
    #[cfg_attr(rydshift, rydshift::host(getter = "hasUAVisualTransition"))]
    pub fn has_ua_visual_transition(
        &self,
        feature: crate::features::PopStateEventHasUaVisualTransition,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }
}
