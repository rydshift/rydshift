// What `css-fonts-5` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CSSFontFaceDescriptors`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSFontFaceDescriptors).
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSFontFaceDescriptors"))]
pub struct CssFontFaceDescriptors {
    pub(in crate::web::sys) parent: CssStyleDeclaration,
}

impl std::ops::Deref for CssFontFaceDescriptors {
    type Target = CssStyleDeclaration;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssStyleDeclaration {
        &self.parent
    }
}

impl Clone for CssFontFaceDescriptors {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssFontFaceDescriptors {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssFontFaceDescriptors {}

impl Handle for CssFontFaceDescriptors {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssFontFaceDescriptors {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSFontFaceDescriptors"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssFontFaceDescriptors {
    /// `CSSFontFaceDescriptors.src`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.src`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "src"))]
    pub fn src(&self) -> String {
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.src`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.src`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "src"))]
    pub fn set_src(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.fontFamily`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.fontFamily`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fontFamily"))]
    pub fn font_family(&self) -> String {
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.fontFamily`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.fontFamily`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "fontFamily"))]
    pub fn set_font_family(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.fontStyle`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.fontStyle`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fontStyle"))]
    pub fn font_style(&self) -> String {
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.fontStyle`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.fontStyle`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "fontStyle"))]
    pub fn set_font_style(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.fontWeight`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.fontWeight`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fontWeight"))]
    pub fn font_weight(&self) -> String {
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.fontWeight`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.fontWeight`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "fontWeight"))]
    pub fn set_font_weight(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.fontStretch`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.fontStretch`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fontStretch"))]
    pub fn font_stretch(&self) -> String {
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.fontStretch`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.fontStretch`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "fontStretch"))]
    pub fn set_font_stretch(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
