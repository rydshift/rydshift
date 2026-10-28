// What `css-fonts-5` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CssFontFaceDescriptors {
    /// `CSSFontFaceDescriptors.fontWidth`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.fontWidth`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fontWidth"))]
    pub fn font_width(
        &self,
        feature: crate::web::sys::features::CssFontFaceDescriptorsFontWidth,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.fontWidth`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.fontWidth`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "fontWidth"))]
    pub fn set_font_width(
        &self,
        feature: crate::web::sys::features::CssFontFaceDescriptorsFontWidth,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.sizeAdjust`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.sizeAdjust`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sizeAdjust"))]
    pub fn size_adjust(&self) -> String {
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.sizeAdjust`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.sizeAdjust`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "sizeAdjust"))]
    pub fn set_size_adjust(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.unicodeRange`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.unicodeRange`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "unicodeRange"))]
    pub fn unicode_range(&self) -> String {
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.unicodeRange`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.unicodeRange`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "unicodeRange"))]
    pub fn set_unicode_range(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.fontFeatureSettings`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.fontFeatureSettings`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fontFeatureSettings"))]
    pub fn font_feature_settings(&self) -> String {
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.fontFeatureSettings`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.fontFeatureSettings`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "fontFeatureSettings"))]
    pub fn set_font_feature_settings(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.fontVariationSettings`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.fontVariationSettings`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fontVariationSettings"))]
    pub fn font_variation_settings(
        &self,
        feature: crate::web::sys::features::CssFontFaceDescriptorsFontVariationSettings,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `CSSFontFaceDescriptors.fontVariationSettings`, written.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.CSSFontFaceDescriptors.fontVariationSettings`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "fontVariationSettings"))]
    pub fn set_font_variation_settings(
        &self,
        feature: crate::web::sys::features::CssFontFaceDescriptorsFontVariationSettings,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
