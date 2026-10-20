// What `css-contain` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `ContentVisibilityAutoStateChangeEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/ContentVisibilityAutoStateChangeEvent).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ContentVisibilityAutoStateChangeEvent`).
#[cfg_attr(
    rydshift,
    rydshift::host(interface = "ContentVisibilityAutoStateChangeEvent")
)]
pub struct ContentVisibilityAutoStateChangeEvent {
    pub(in crate::sys) parent: Event,
}

impl std::ops::Deref for ContentVisibilityAutoStateChangeEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for ContentVisibilityAutoStateChangeEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ContentVisibilityAutoStateChangeEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ContentVisibilityAutoStateChangeEvent {}

impl Handle for ContentVisibilityAutoStateChangeEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ContentVisibilityAutoStateChangeEvent {
    #[cfg_attr(
        rydshift,
        rydshift::host(instance_of = "ContentVisibilityAutoStateChangeEvent")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ContentVisibilityAutoStateChangeEvent {
    /// `new ContentVisibilityAutoStateChangeEvent(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ContentVisibilityAutoStateChangeEvent.ContentVisibilityAutoStateChangeEvent`).
    #[cfg_attr(
        rydshift,
        rydshift::host(constructor = "ContentVisibilityAutoStateChangeEvent")
    )]
    pub fn new(
        scope: &Window,
        feature: crate::features::ContentVisibilityAutoStateChangeEvent,
        type_: &str,
    ) -> ContentVisibilityAutoStateChangeEvent {
        let _ = (feature, type_);
        match scope.absent {}
    }

    /// `new ContentVisibilityAutoStateChangeEvent(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ContentVisibilityAutoStateChangeEvent.ContentVisibilityAutoStateChangeEvent`).
    #[cfg_attr(
        rydshift,
        rydshift::host(constructor = "ContentVisibilityAutoStateChangeEvent")
    )]
    pub fn new_with_event_init_dict(
        scope: &Window,
        feature: crate::features::ContentVisibilityAutoStateChangeEvent,
        type_: &str,
        event_init_dict: &ContentVisibilityAutoStateChangeEventInit,
    ) -> ContentVisibilityAutoStateChangeEvent {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `ContentVisibilityAutoStateChangeEvent.skipped`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ContentVisibilityAutoStateChangeEvent.skipped`).
    #[cfg_attr(rydshift, rydshift::host(getter = "skipped"))]
    pub fn skipped(&self) -> bool {
        match self.absent {}
    }
}

/// The dictionary `ContentVisibilityAutoStateChangeEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ContentVisibilityAutoStateChangeEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "skipped"))]
    pub skipped: Option<bool>,
}
