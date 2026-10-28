// What `mediacapture-extensions` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlMicrophoneElement {
    /// `HTMLMicrophoneElement.track`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLMicrophoneElement.track`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "track"))]
    pub fn track(&self) -> Option<MediaStreamTrack> {
        match self.absent {}
    }

    /// `HTMLMicrophoneElement.error`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLMicrophoneElement.error`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "error"))]
    pub fn error(&self) -> Option<DomException> {
        match self.absent {}
    }

    /// `HTMLMicrophoneElement.setConstraints`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLMicrophoneElement.setConstraints`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setConstraints"))]
    pub fn set_constraints(&self) {
        match self.absent {}
    }

    /// `HTMLMicrophoneElement.setConstraints`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLMicrophoneElement.setConstraints`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setConstraints"))]
    pub fn set_constraints_with_constraints(&self, constraints: &MediaTrackConstraintSet) {
        let _ = constraints;
        match self.absent {}
    }

    /// `HTMLMicrophoneElement.ontrack`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLMicrophoneElement.track_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ontrack"))]
    pub fn ontrack(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLMicrophoneElement.ontrack`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLMicrophoneElement.track_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ontrack"))]
    pub fn set_ontrack(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMicrophoneElement.onerror`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLMicrophoneElement.error_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onerror"))]
    pub fn onerror(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLMicrophoneElement.onerror`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLMicrophoneElement.error_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onerror"))]
    pub fn set_onerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMicrophoneElement.oncancel`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLMicrophoneElement.cancel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oncancel"))]
    pub fn oncancel(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLMicrophoneElement.oncancel`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLMicrophoneElement.cancel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oncancel"))]
    pub fn set_oncancel(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `HTMLUserMediaElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLUserMediaElement).
/// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLUserMediaElement`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLUserMediaElement"))]
pub struct HtmlUserMediaElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlUserMediaElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlUserMediaElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlUserMediaElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlUserMediaElement {}

impl Handle for HtmlUserMediaElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlUserMediaElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLUserMediaElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
