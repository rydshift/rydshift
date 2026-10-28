// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CanvasRenderingContext2D {
    /// `CanvasRenderingContext2D.lang`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.lang`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lang"))]
    pub fn lang(&self, feature: crate::web::sys::features::CanvasRenderingContext2DLang) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.lang`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.lang`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "lang"))]
    pub fn set_lang(
        &self,
        feature: crate::web::sys::features::CanvasRenderingContext2DLang,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.font`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.font`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "font"))]
    pub fn font(&self, feature: crate::web::sys::features::CanvasRenderingContext2DFont) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.font`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CanvasRenderingContext2D.font`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "font"))]
    pub fn set_font(
        &self,
        feature: crate::web::sys::features::CanvasRenderingContext2DFont,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.textAlign`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "textAlign"))]
    pub fn text_align(&self) -> CanvasTextAlign {
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.textAlign`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "textAlign"))]
    pub fn set_text_align(&self, value: CanvasTextAlign) {
        let _ = value;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.textBaseline`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "textBaseline"))]
    pub fn text_baseline(&self) -> CanvasTextBaseline {
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.textBaseline`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "textBaseline"))]
    pub fn set_text_baseline(&self, value: CanvasTextBaseline) {
        let _ = value;
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.direction`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "direction"))]
    pub fn direction(&self) -> CanvasDirection {
        match self.absent {}
    }

    /// `CanvasRenderingContext2D.direction`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "direction"))]
    pub fn set_direction(&self, value: CanvasDirection) {
        let _ = value;
        match self.absent {}
    }
}
