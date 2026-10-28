// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl NavigationTransition {
    /// `NavigationTransition.navigationType`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationTransition.navigationType`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "navigationType"))]
    pub fn navigation_type(&self) -> NavigationType {
        match self.absent {}
    }

    /// `NavigationTransition.from`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationTransition.from`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "from"))]
    pub fn from(&self) -> NavigationHistoryEntry {
        match self.absent {}
    }

    /// `NavigationTransition.to`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NavigationTransition.to`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "to"))]
    pub fn to(
        &self,
        feature: crate::web::sys::features::NavigationTransitionTo,
    ) -> NavigationDestination {
        let _ = feature;
        match self.absent {}
    }

    /// `NavigationTransition.committed`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.NavigationTransition.committed`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "committed", throws, promise))]
    pub fn committed(
        &self,
        feature: crate::web::sys::features::NavigationTransitionCommitted,
    ) -> Promised<Result<(), JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `NavigationTransition.finished`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationTransition.finished`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "finished", throws, promise))]
    pub fn finished(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }
}

/// `NavigationActivation`: [MDN](https://developer.mozilla.org/docs/Web/API/NavigationActivation).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationActivation`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "NavigationActivation"))]
pub struct NavigationActivation {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for NavigationActivation {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for NavigationActivation {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for NavigationActivation {}

impl Handle for NavigationActivation {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for NavigationActivation {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "NavigationActivation"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl NavigationActivation {
    /// `NavigationActivation.from`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationActivation.from`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "from"))]
    pub fn from(&self) -> Option<NavigationHistoryEntry> {
        match self.absent {}
    }

    /// `NavigationActivation.entry`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationActivation.entry`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "entry"))]
    pub fn entry(&self) -> NavigationHistoryEntry {
        match self.absent {}
    }

    /// `NavigationActivation.navigationType`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationActivation.navigationType`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "navigationType"))]
    pub fn navigation_type(&self) -> NavigationType {
        match self.absent {}
    }
}

/// `NavigateEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/NavigateEvent).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigateEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "NavigateEvent"))]
pub struct NavigateEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for NavigateEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for NavigateEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for NavigateEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for NavigateEvent {}

impl Handle for NavigateEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for NavigateEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "NavigateEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
