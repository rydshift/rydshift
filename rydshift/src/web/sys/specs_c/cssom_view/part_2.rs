// What `cssom-view` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl VisualViewport {
    /// `VisualViewport.offsetLeft`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "offsetLeft"))]
    pub fn offset_left(&self) -> f64 {
        match self.absent {}
    }

    /// `VisualViewport.offsetTop`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "offsetTop"))]
    pub fn offset_top(&self) -> f64 {
        match self.absent {}
    }

    /// `VisualViewport.pageLeft`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pageLeft"))]
    pub fn page_left(&self) -> f64 {
        match self.absent {}
    }

    /// `VisualViewport.pageTop`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pageTop"))]
    pub fn page_top(&self) -> f64 {
        match self.absent {}
    }

    /// `VisualViewport.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> f64 {
        match self.absent {}
    }

    /// `VisualViewport.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> f64 {
        match self.absent {}
    }

    /// `VisualViewport.scale`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "scale"))]
    pub fn scale(&self) -> f64 {
        match self.absent {}
    }

    /// `VisualViewport.onresize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onresize"))]
    pub fn onresize(&self) -> JsValue {
        match self.absent {}
    }

    /// `VisualViewport.onresize`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onresize"))]
    pub fn set_onresize(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `VisualViewport.onscroll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onscroll"))]
    pub fn onscroll(&self) -> JsValue {
        match self.absent {}
    }
}

impl VisualViewport {
    /// `VisualViewport.onscroll`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onscroll"))]
    pub fn set_onscroll(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `VisualViewport.onscrollend`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.VisualViewport.scrollend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onscrollend"))]
    pub fn onscrollend(
        &self,
        feature: crate::web::sys::features::VisualViewportOnscrollend,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `VisualViewport.onscrollend`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.VisualViewport.scrollend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onscrollend"))]
    pub fn set_onscrollend(
        &self,
        feature: crate::web::sys::features::VisualViewportOnscrollend,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl Document {
    /// `Document.elementFromPoint`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "elementFromPoint"))]
    pub fn element_from_point(&self, x: f64, y: f64) -> Option<Element> {
        let _ = (x, y);
        match self.absent {}
    }

    /// `Document.elementsFromPoint`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "elementsFromPoint"))]
    pub fn elements_from_point(&self, x: f64, y: f64) -> Vec<Element> {
        let _ = (x, y);
        match self.absent {}
    }

    /// `Document.caretPositionFromPoint`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.caretPositionFromPoint`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "caretPositionFromPoint"))]
    pub fn caret_position_from_point(
        &self,
        feature: crate::web::sys::features::DocumentCaretPositionFromPoint,
        x: f64,
        y: f64,
    ) -> Option<CaretPosition> {
        let _ = (feature, x, y);
        match self.absent {}
    }

    /// `Document.caretPositionFromPoint`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.caretPositionFromPoint`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "caretPositionFromPoint"))]
    pub fn caret_position_from_point_with_options(
        &self,
        feature: crate::web::sys::features::DocumentCaretPositionFromPoint,
        x: f64,
        y: f64,
        options: &CaretPositionFromPointOptions,
    ) -> Option<CaretPosition> {
        let _ = (feature, x, y, options);
        match self.absent {}
    }

    /// `Document.scrollingElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "scrollingElement"))]
    pub fn scrolling_element(&self) -> Option<Element> {
        match self.absent {}
    }
}
