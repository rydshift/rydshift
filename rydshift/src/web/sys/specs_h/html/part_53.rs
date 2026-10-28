// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlVideoElement {
    /// `HTMLVideoElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLVideoElement.width`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "width"))]
    pub fn set_width(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLVideoElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLVideoElement.height`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "height"))]
    pub fn set_height(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLVideoElement.videoWidth`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "videoWidth"))]
    pub fn video_width(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLVideoElement.videoHeight`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "videoHeight"))]
    pub fn video_height(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLVideoElement.poster`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "poster"))]
    pub fn poster(&self) -> String {
        match self.absent {}
    }

    /// `HTMLVideoElement.poster`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "poster"))]
    pub fn set_poster(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLVideoElement.playsInline`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLVideoElement.playsInline`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "playsInline"))]
    pub fn plays_inline(
        &self,
        feature: crate::web::sys::features::HtmlVideoElementPlaysInline,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLVideoElement.playsInline`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLVideoElement.playsInline`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "playsInline"))]
    pub fn set_plays_inline(
        &self,
        feature: crate::web::sys::features::HtmlVideoElementPlaysInline,
        value: bool,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `HTMLAudioElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLAudioElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLAudioElement"))]
pub struct HtmlAudioElement {
    pub(in crate::web::sys) parent: HtmlMediaElement,
}

impl std::ops::Deref for HtmlAudioElement {
    type Target = HtmlMediaElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlMediaElement {
        &self.parent
    }
}

impl Clone for HtmlAudioElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlAudioElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlAudioElement {}

impl Handle for HtmlAudioElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlAudioElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLAudioElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `HTMLTrackElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLTrackElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLTrackElement"))]
pub struct HtmlTrackElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlTrackElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlTrackElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlTrackElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlTrackElement {}

impl Handle for HtmlTrackElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlTrackElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLTrackElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
