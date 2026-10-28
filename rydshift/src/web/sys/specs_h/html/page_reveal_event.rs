// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `PageRevealEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/PageRevealEvent).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PageRevealEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PageRevealEvent"))]
pub struct PageRevealEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for PageRevealEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for PageRevealEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PageRevealEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PageRevealEvent {}

impl Handle for PageRevealEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PageRevealEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PageRevealEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PageRevealEvent {
    /// `new PageRevealEvent(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PageRevealEvent.PageRevealEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "PageRevealEvent"))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::PageRevealEvent,
        type_: &str,
    ) -> PageRevealEvent {
        let _ = (feature, type_);
        match scope.absent {}
    }

    /// `new PageRevealEvent(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PageRevealEvent.PageRevealEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "PageRevealEvent"))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        feature: crate::web::sys::features::PageRevealEvent,
        type_: &str,
        event_init_dict: &PageRevealEventInit,
    ) -> PageRevealEvent {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `PageRevealEvent.viewTransition`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PageRevealEvent.viewTransition`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "viewTransition"))]
    pub fn view_transition(
        &self,
        feature: crate::web::sys::features::PageRevealEventViewTransition,
    ) -> Option<ViewTransition> {
        let _ = feature;
        match self.absent {}
    }
}

/// `PageTransitionEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/PageTransitionEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PageTransitionEvent"))]
pub struct PageTransitionEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for PageTransitionEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for PageTransitionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PageTransitionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PageTransitionEvent {}

impl Handle for PageTransitionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PageTransitionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PageTransitionEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PageTransitionEvent {
    /// `new PageTransitionEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "PageTransitionEvent", throws)
    )]
    pub fn new(scope: &Window, type_: &str) -> Result<PageTransitionEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new PageTransitionEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "PageTransitionEvent", throws)
    )]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &PageTransitionEventInit,
    ) -> Result<PageTransitionEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `PageTransitionEvent.persisted`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "persisted"))]
    pub fn persisted(&self) -> bool {
        match self.absent {}
    }
}

/// `BeforeUnloadEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/BeforeUnloadEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "BeforeUnloadEvent"))]
pub struct BeforeUnloadEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for BeforeUnloadEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for BeforeUnloadEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for BeforeUnloadEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for BeforeUnloadEvent {}

impl Handle for BeforeUnloadEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for BeforeUnloadEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "BeforeUnloadEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
