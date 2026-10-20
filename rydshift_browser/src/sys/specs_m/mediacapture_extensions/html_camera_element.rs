// What `mediacapture-extensions` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HTMLCameraElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLCameraElement).
/// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLCameraElement`).
#[cfg_attr(rydshift, rydshift::host(interface = "HTMLCameraElement"))]
pub struct HtmlCameraElement {
    pub(in crate::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlCameraElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlCameraElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlCameraElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlCameraElement {}

impl Handle for HtmlCameraElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlCameraElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLCameraElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlCameraElement {
    /// `HTMLCameraElement.track`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLCameraElement.track`).
    #[cfg_attr(rydshift, rydshift::host(getter = "track"))]
    pub fn track(&self) -> Option<MediaStreamTrack> {
        match self.absent {}
    }

    /// `HTMLCameraElement.error`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLCameraElement.error`).
    #[cfg_attr(rydshift, rydshift::host(getter = "error"))]
    pub fn error(&self) -> Option<DomException> {
        match self.absent {}
    }

    /// `HTMLCameraElement.setConstraints`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLCameraElement.setConstraints`).
    #[cfg_attr(rydshift, rydshift::host(method = "setConstraints"))]
    pub fn set_constraints(&self) {
        match self.absent {}
    }

    /// `HTMLCameraElement.setConstraints`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLCameraElement.setConstraints`).
    #[cfg_attr(rydshift, rydshift::host(method = "setConstraints"))]
    pub fn set_constraints_with_constraints(&self, constraints: &MediaTrackConstraintSet) {
        let _ = constraints;
        match self.absent {}
    }

    /// `HTMLCameraElement.ontrack`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLCameraElement.track_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ontrack"))]
    pub fn ontrack(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLCameraElement.ontrack`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLCameraElement.track_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "ontrack"))]
    pub fn set_ontrack(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLCameraElement.onerror`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLCameraElement.error_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onerror"))]
    pub fn onerror(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLCameraElement.onerror`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLCameraElement.error_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onerror"))]
    pub fn set_onerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLCameraElement.oncancel`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLCameraElement.cancel_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "oncancel"))]
    pub fn oncancel(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLCameraElement.oncancel`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLCameraElement.cancel_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "oncancel"))]
    pub fn set_oncancel(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `HTMLMicrophoneElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLMicrophoneElement).
/// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLMicrophoneElement`).
#[cfg_attr(rydshift, rydshift::host(interface = "HTMLMicrophoneElement"))]
pub struct HtmlMicrophoneElement {
    pub(in crate::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlMicrophoneElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlMicrophoneElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlMicrophoneElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlMicrophoneElement {}

impl Handle for HtmlMicrophoneElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlMicrophoneElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLMicrophoneElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
