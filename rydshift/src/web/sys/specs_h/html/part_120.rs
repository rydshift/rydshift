// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl OffscreenCanvasRenderingContext2D {
    /// `OffscreenCanvasRenderingContext2D.fontKerning`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.fontKerning`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fontKerning"))]
    pub fn font_kerning(
        &self,
        feature: crate::web::sys::features::OffscreenCanvasRenderingContext2DFontKerning,
    ) -> CanvasFontKerning {
        let _ = feature;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.fontKerning`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.fontKerning`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "fontKerning"))]
    pub fn set_font_kerning(
        &self,
        feature: crate::web::sys::features::OffscreenCanvasRenderingContext2DFontKerning,
        value: CanvasFontKerning,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.fontStretch`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.fontStretch`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fontStretch"))]
    pub fn font_stretch(
        &self,
        feature: crate::web::sys::features::OffscreenCanvasRenderingContext2DFontStretch,
    ) -> CanvasFontStretch {
        let _ = feature;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.fontStretch`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.fontStretch`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "fontStretch"))]
    pub fn set_font_stretch(
        &self,
        feature: crate::web::sys::features::OffscreenCanvasRenderingContext2DFontStretch,
        value: CanvasFontStretch,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.fontVariantCaps`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.fontVariantCaps`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fontVariantCaps"))]
    pub fn font_variant_caps(
        &self,
        feature: crate::web::sys::features::OffscreenCanvasRenderingContext2DFontVariantCaps,
    ) -> CanvasFontVariantCaps {
        let _ = feature;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.fontVariantCaps`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.fontVariantCaps`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "fontVariantCaps"))]
    pub fn set_font_variant_caps(
        &self,
        feature: crate::web::sys::features::OffscreenCanvasRenderingContext2DFontVariantCaps,
        value: CanvasFontVariantCaps,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.textRendering`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.textRendering`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "textRendering"))]
    pub fn text_rendering(
        &self,
        feature: crate::web::sys::features::OffscreenCanvasRenderingContext2DTextRendering,
    ) -> CanvasTextRendering {
        let _ = feature;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.textRendering`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.textRendering`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "textRendering"))]
    pub fn set_text_rendering(
        &self,
        feature: crate::web::sys::features::OffscreenCanvasRenderingContext2DTextRendering,
        value: CanvasTextRendering,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.wordSpacing`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.wordSpacing`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "wordSpacing"))]
    pub fn word_spacing(
        &self,
        feature: crate::web::sys::features::OffscreenCanvasRenderingContext2DWordSpacing,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.wordSpacing`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.wordSpacing`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "wordSpacing"))]
    pub fn set_word_spacing(
        &self,
        feature: crate::web::sys::features::OffscreenCanvasRenderingContext2DWordSpacing,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
