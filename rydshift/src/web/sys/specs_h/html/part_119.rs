// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl OffscreenCanvasRenderingContext2D {
    /// `OffscreenCanvasRenderingContext2D.font`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.font`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "font"))]
    pub fn font(
        &self,
        feature: crate::web::sys::features::OffscreenCanvasRenderingContext2DFont,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.font`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.font`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "font"))]
    pub fn set_font(
        &self,
        feature: crate::web::sys::features::OffscreenCanvasRenderingContext2DFont,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.textAlign`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "textAlign"))]
    pub fn text_align(&self) -> CanvasTextAlign {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.textAlign`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "textAlign"))]
    pub fn set_text_align(&self, value: CanvasTextAlign) {
        let _ = value;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.textBaseline`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "textBaseline"))]
    pub fn text_baseline(&self) -> CanvasTextBaseline {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.textBaseline`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "textBaseline"))]
    pub fn set_text_baseline(&self, value: CanvasTextBaseline) {
        let _ = value;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.direction`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "direction"))]
    pub fn direction(&self) -> CanvasDirection {
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.direction`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "direction"))]
    pub fn set_direction(&self, value: CanvasDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.letterSpacing`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.letterSpacing`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "letterSpacing"))]
    pub fn letter_spacing(
        &self,
        feature: crate::web::sys::features::OffscreenCanvasRenderingContext2DLetterSpacing,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `OffscreenCanvasRenderingContext2D.letterSpacing`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.OffscreenCanvasRenderingContext2D.letterSpacing`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "letterSpacing"))]
    pub fn set_letter_spacing(
        &self,
        feature: crate::web::sys::features::OffscreenCanvasRenderingContext2DLetterSpacing,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
