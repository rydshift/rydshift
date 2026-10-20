// What `cssom-view` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Window {
    /// `Window.screenX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "screenX", throws))]
    pub fn screen_x(&self) -> Result<i32, JsError> {
        match self.absent {}
    }

    /// `Window.screenLeft`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "screenLeft"))]
    pub fn screen_left(&self) -> i32 {
        match self.absent {}
    }

    /// `Window.screenY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "screenY", throws))]
    pub fn screen_y(&self) -> Result<i32, JsError> {
        match self.absent {}
    }

    /// `Window.screenTop`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "screenTop"))]
    pub fn screen_top(&self) -> i32 {
        match self.absent {}
    }

    /// `Window.outerWidth`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "outerWidth", throws))]
    pub fn outer_width(&self) -> Result<i32, JsError> {
        match self.absent {}
    }

    /// `Window.outerHeight`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "outerHeight", throws))]
    pub fn outer_height(&self) -> Result<i32, JsError> {
        match self.absent {}
    }

    /// `Window.devicePixelRatio`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Window.devicePixelRatio`).
    #[cfg_attr(rydshift, rydshift::host(getter = "devicePixelRatio"))]
    pub fn device_pixel_ratio(&self, feature: crate::features::WindowDevicePixelRatio) -> f64 {
        let _ = feature;
        match self.absent {}
    }
}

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
