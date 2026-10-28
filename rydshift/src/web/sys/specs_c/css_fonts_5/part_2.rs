// What `css-fonts-5` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CssFontFaceDescriptors {
    /// `CSSFontFaceDescriptors.fontDisplay`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.fontDisplay`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fontDisplay"))]
    pub fn font_display(&self) -> String {
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.fontDisplay`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.fontDisplay`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "fontDisplay"))]
    pub fn set_font_display(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.fontLanguageOverride`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.fontLanguageOverride`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fontLanguageOverride"))]
    pub fn font_language_override(
        &self,
        feature: crate::web::sys::features::CssFontFaceDescriptorsFontLanguageOverride,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.fontLanguageOverride`, written.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.fontLanguageOverride`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "fontLanguageOverride"))]
    pub fn set_font_language_override(
        &self,
        feature: crate::web::sys::features::CssFontFaceDescriptorsFontLanguageOverride,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.ascentOverride`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.ascentOverride`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ascentOverride"))]
    pub fn ascent_override(
        &self,
        feature: crate::web::sys::features::CssFontFaceDescriptorsAscentOverride,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.ascentOverride`, written.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.ascentOverride`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ascentOverride"))]
    pub fn set_ascent_override(
        &self,
        feature: crate::web::sys::features::CssFontFaceDescriptorsAscentOverride,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.descentOverride`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.descentOverride`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "descentOverride"))]
    pub fn descent_override(
        &self,
        feature: crate::web::sys::features::CssFontFaceDescriptorsDescentOverride,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.descentOverride`, written.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.descentOverride`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "descentOverride"))]
    pub fn set_descent_override(
        &self,
        feature: crate::web::sys::features::CssFontFaceDescriptorsDescentOverride,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.lineGapOverride`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.lineGapOverride`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lineGapOverride"))]
    pub fn line_gap_override(
        &self,
        feature: crate::web::sys::features::CssFontFaceDescriptorsLineGapOverride,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.lineGapOverride`, written.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.lineGapOverride`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "lineGapOverride"))]
    pub fn set_line_gap_override(
        &self,
        feature: crate::web::sys::features::CssFontFaceDescriptorsLineGapOverride,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `CSSFontFaceRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSFontFaceRule).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSFontFaceRule"))]
pub struct CssFontFaceRule {
    pub(in crate::web::sys) parent: CssRule,
}

impl std::ops::Deref for CssFontFaceRule {
    type Target = CssRule;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssRule {
        &self.parent
    }
}

impl Clone for CssFontFaceRule {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssFontFaceRule {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssFontFaceRule {}

impl Handle for CssFontFaceRule {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssFontFaceRule {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSFontFaceRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssFontFaceRule {
    /// `CSSFontFaceRule.style`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "style"))]
    pub fn style(&self) -> CssStyleDeclaration {
        match self.absent {}
    }
}
