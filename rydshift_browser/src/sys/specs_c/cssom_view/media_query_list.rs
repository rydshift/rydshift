// What `cssom-view` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `MediaQueryList`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaQueryList).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "MediaQueryList"))]
pub struct MediaQueryList {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for MediaQueryList {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for MediaQueryList {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaQueryList {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaQueryList {}

impl Handle for MediaQueryList {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaQueryList {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "MediaQueryList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MediaQueryList {
    /// `MediaQueryList.media`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "media"))]
    pub fn media(&self) -> String {
        match self.absent {}
    }

    /// `MediaQueryList.matches`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "matches"))]
    pub fn matches(&self) -> bool {
        match self.absent {}
    }

    /// `MediaQueryList.addListener`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaQueryList.addListener`).
    #[cfg_attr(rydshift, rydshift::host(method = "addListener"))]
    pub fn add_listener(&self, callback: Option<&JsFunction>) {
        let _ = callback;
        match self.absent {}
    }

    /// `MediaQueryList.removeListener`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaQueryList.removeListener`).
    #[cfg_attr(rydshift, rydshift::host(method = "removeListener"))]
    pub fn remove_listener(&self, callback: Option<&JsFunction>) {
        let _ = callback;
        match self.absent {}
    }

    /// `MediaQueryList.onchange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onchange"))]
    pub fn onchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `MediaQueryList.onchange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onchange"))]
    pub fn set_onchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `MediaQueryListEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaQueryListEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "MediaQueryListEvent"))]
pub struct MediaQueryListEvent {
    pub(in crate::sys) parent: Event,
}

impl std::ops::Deref for MediaQueryListEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for MediaQueryListEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaQueryListEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaQueryListEvent {}

impl Handle for MediaQueryListEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaQueryListEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "MediaQueryListEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MediaQueryListEvent {
    /// `new MediaQueryListEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "MediaQueryListEvent", throws))]
    pub fn new(scope: &Window, type_: &str) -> Result<MediaQueryListEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new MediaQueryListEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "MediaQueryListEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &MediaQueryListEventInit,
    ) -> Result<MediaQueryListEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `MediaQueryListEvent.media`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "media"))]
    pub fn media(&self) -> String {
        match self.absent {}
    }

    /// `MediaQueryListEvent.matches`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "matches"))]
    pub fn matches(&self) -> bool {
        match self.absent {}
    }
}
