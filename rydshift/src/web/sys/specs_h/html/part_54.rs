// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlTrackElement {
    /// `HTMLTrackElement.kind`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "kind"))]
    pub fn kind(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTrackElement.kind`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "kind"))]
    pub fn set_kind(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTrackElement.src`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "src"))]
    pub fn src(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTrackElement.src`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "src"))]
    pub fn set_src(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTrackElement.srclang`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "srclang"))]
    pub fn srclang(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTrackElement.srclang`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "srclang"))]
    pub fn set_srclang(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTrackElement.label`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `HTMLTrackElement.label`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "label"))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLTrackElement.default`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "default"))]
    pub fn default(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLTrackElement.default`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "default"))]
    pub fn set_default(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl HtmlTrackElement {
    /// `HTMLTrackElement.readyState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "readyState"))]
    pub fn ready_state(&self) -> u16 {
        match self.absent {}
    }

    /// `HTMLTrackElement.track`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "track"))]
    pub fn track(&self) -> TextTrack {
        match self.absent {}
    }
}

impl HtmlTrackElement {
    /// `HTMLTrackElement.NONE`.
    pub const NONE: u16 = 0;

    /// `HTMLTrackElement.LOADING`.
    pub const LOADING: u16 = 1;

    /// `HTMLTrackElement.LOADED`.
    pub const LOADED: u16 = 2;

    /// `HTMLTrackElement.ERROR`.
    pub const ERROR: u16 = 3;
}

/// `HTMLMediaElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLMediaElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLMediaElement"))]
pub struct HtmlMediaElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlMediaElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlMediaElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlMediaElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlMediaElement {}

impl Handle for HtmlMediaElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlMediaElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLMediaElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
