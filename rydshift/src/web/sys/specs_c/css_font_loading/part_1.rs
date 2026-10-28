// What `css-font-loading` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl FontFace {
    /// `FontFace.unicodeRange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "unicodeRange"))]
    pub fn unicode_range(&self) -> String {
        match self.absent {}
    }

    /// `FontFace.unicodeRange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "unicodeRange"))]
    pub fn set_unicode_range(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `FontFace.featureSettings`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.FontFace.featureSettings`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "featureSettings"))]
    pub fn feature_settings(
        &self,
        feature: crate::web::sys::features::FontFaceFeatureSettings,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `FontFace.featureSettings`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.FontFace.featureSettings`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "featureSettings"))]
    pub fn set_feature_settings(
        &self,
        feature: crate::web::sys::features::FontFaceFeatureSettings,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `FontFace.variationSettings`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFace.variationSettings`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "variationSettings"))]
    pub fn variation_settings(
        &self,
        feature: crate::web::sys::features::FontFaceVariationSettings,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `FontFace.variationSettings`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFace.variationSettings`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "variationSettings"))]
    pub fn set_variation_settings(
        &self,
        feature: crate::web::sys::features::FontFaceVariationSettings,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `FontFace.display`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "display"))]
    pub fn display(&self) -> String {
        match self.absent {}
    }

    /// `FontFace.display`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "display"))]
    pub fn set_display(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `FontFace.ascentOverride`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFace.ascentOverride`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ascentOverride"))]
    pub fn ascent_override(
        &self,
        feature: crate::web::sys::features::FontFaceAscentOverride,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `FontFace.ascentOverride`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFace.ascentOverride`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ascentOverride"))]
    pub fn set_ascent_override(
        &self,
        feature: crate::web::sys::features::FontFaceAscentOverride,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl FontFace {
    /// `FontFace.descentOverride`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFace.descentOverride`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "descentOverride"))]
    pub fn descent_override(
        &self,
        feature: crate::web::sys::features::FontFaceDescentOverride,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `FontFace.descentOverride`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFace.descentOverride`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "descentOverride"))]
    pub fn set_descent_override(
        &self,
        feature: crate::web::sys::features::FontFaceDescentOverride,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `FontFace.lineGapOverride`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFace.lineGapOverride`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lineGapOverride"))]
    pub fn line_gap_override(
        &self,
        feature: crate::web::sys::features::FontFaceLineGapOverride,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `FontFace.lineGapOverride`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFace.lineGapOverride`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "lineGapOverride"))]
    pub fn set_line_gap_override(
        &self,
        feature: crate::web::sys::features::FontFaceLineGapOverride,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `FontFace.status`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "status"))]
    pub fn status(&self) -> FontFaceLoadStatus {
        match self.absent {}
    }

    /// `FontFace.load`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "load", promise))]
    pub fn load(&self) -> Promised<FontFace> {
        match self.absent {}
    }

    /// `FontFace.loaded`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "loaded", throws, promise))]
    pub fn loaded(&self) -> Promised<Result<FontFace, JsError>> {
        match self.absent {}
    }
}
