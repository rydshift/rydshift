// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CanvasRenderingContext2D {
    /// `CanvasRenderingContext2D.letterSpacing`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.letterSpacing`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "letterSpacing"))]
    pub fn letter_spacing(
        &self,
        feature: crate::web::sys::features::CanvasRenderingContext2DLetterSpacing,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.letterSpacing`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.letterSpacing`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "letterSpacing"))]
    pub fn set_letter_spacing(
        &self,
        feature: crate::web::sys::features::CanvasRenderingContext2DLetterSpacing,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.fontKerning`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.fontKerning`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fontKerning"))]
    pub fn font_kerning(
        &self,
        feature: crate::web::sys::features::CanvasRenderingContext2DFontKerning,
    ) -> CanvasFontKerning {
        let _ = feature;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.fontKerning`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.fontKerning`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "fontKerning"))]
    pub fn set_font_kerning(
        &self,
        feature: crate::web::sys::features::CanvasRenderingContext2DFontKerning,
        value: CanvasFontKerning,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.fontStretch`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.fontStretch`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fontStretch"))]
    pub fn font_stretch(
        &self,
        feature: crate::web::sys::features::CanvasRenderingContext2DFontStretch,
    ) -> CanvasFontStretch {
        let _ = feature;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.fontStretch`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.fontStretch`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "fontStretch"))]
    pub fn set_font_stretch(
        &self,
        feature: crate::web::sys::features::CanvasRenderingContext2DFontStretch,
        value: CanvasFontStretch,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.fontVariantCaps`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.fontVariantCaps`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fontVariantCaps"))]
    pub fn font_variant_caps(
        &self,
        feature: crate::web::sys::features::CanvasRenderingContext2DFontVariantCaps,
    ) -> CanvasFontVariantCaps {
        let _ = feature;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.fontVariantCaps`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.fontVariantCaps`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "fontVariantCaps"))]
    pub fn set_font_variant_caps(
        &self,
        feature: crate::web::sys::features::CanvasRenderingContext2DFontVariantCaps,
        value: CanvasFontVariantCaps,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.textRendering`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.textRendering`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "textRendering"))]
    pub fn text_rendering(
        &self,
        feature: crate::web::sys::features::CanvasRenderingContext2DTextRendering,
    ) -> CanvasTextRendering {
        let _ = feature;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.textRendering`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.textRendering`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "textRendering"))]
    pub fn set_text_rendering(
        &self,
        feature: crate::web::sys::features::CanvasRenderingContext2DTextRendering,
        value: CanvasTextRendering,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
