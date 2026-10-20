// What `cssom-view` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl MouseEvent {
    /// `MouseEvent.pageX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "pageX"))]
    pub fn page_x(&self) -> f64 {
        match self.absent {}
    }

    /// `MouseEvent.pageY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "pageY"))]
    pub fn page_y(&self) -> f64 {
        match self.absent {}
    }

    /// `MouseEvent.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "x"))]
    pub fn x(&self) -> f64 {
        match self.absent {}
    }

    /// `MouseEvent.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "y"))]
    pub fn y(&self) -> f64 {
        match self.absent {}
    }

    /// `MouseEvent.offsetX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "offsetX"))]
    pub fn offset_x(&self) -> f64 {
        match self.absent {}
    }

    /// `MouseEvent.offsetY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "offsetY"))]
    pub fn offset_y(&self) -> f64 {
        match self.absent {}
    }
}

impl Document {
    /// `Document.elementFromPoint`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "elementFromPoint"))]
    pub fn element_from_point(&self, x: f64, y: f64) -> Option<Element> {
        let _ = (x, y);
        match self.absent {}
    }

    /// `Document.elementsFromPoint`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "elementsFromPoint"))]
    pub fn elements_from_point(&self, x: f64, y: f64) -> Vec<Element> {
        let _ = (x, y);
        match self.absent {}
    }

    /// `Document.caretPositionFromPoint`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.caretPositionFromPoint`).
    #[cfg_attr(rydshift, rydshift::host(method = "caretPositionFromPoint"))]
    pub fn caret_position_from_point(
        &self,
        feature: crate::features::DocumentCaretPositionFromPoint,
        x: f64,
        y: f64,
    ) -> Option<CaretPosition> {
        let _ = (feature, x, y);
        match self.absent {}
    }

    /// `Document.caretPositionFromPoint`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.caretPositionFromPoint`).
    #[cfg_attr(rydshift, rydshift::host(method = "caretPositionFromPoint"))]
    pub fn caret_position_from_point_with_options(
        &self,
        feature: crate::features::DocumentCaretPositionFromPoint,
        x: f64,
        y: f64,
        options: &CaretPositionFromPointOptions,
    ) -> Option<CaretPosition> {
        let _ = (feature, x, y, options);
        match self.absent {}
    }

    /// `Document.scrollingElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "scrollingElement"))]
    pub fn scrolling_element(&self) -> Option<Element> {
        match self.absent {}
    }
}

impl Element {
    /// `Element.getClientRects`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getClientRects"))]
    pub fn get_client_rects(&self) -> DomRectList {
        match self.absent {}
    }

    /// `Element.getBoundingClientRect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getBoundingClientRect"))]
    pub fn get_bounding_client_rect(&self) -> DomRect {
        match self.absent {}
    }

    /// `Element.checkVisibility`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "checkVisibility"))]
    pub fn check_visibility(&self) -> bool {
        match self.absent {}
    }

    /// `Element.checkVisibility`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "checkVisibility"))]
    pub fn check_visibility_with_options(&self, options: &CheckVisibilityOptions) -> bool {
        let _ = options;
        match self.absent {}
    }

    /// `Element.scrollIntoView`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "scrollIntoView", promise))]
    pub fn scroll_into_view(&self) -> Option<Promised<()>> {
        match self.absent {}
    }

    /// `Element.scrollIntoView`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "scrollIntoView", promise))]
    pub fn scroll_into_view_with_arg(
        &self,
        arg: BooleanOrScrollIntoViewOptions,
    ) -> Option<Promised<()>> {
        let _ = arg;
        match self.absent {}
    }

    /// `Element.scroll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "scroll", promise))]
    pub fn scroll(&self) -> Option<Promised<()>> {
        match self.absent {}
    }

    /// `Element.scroll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "scroll", promise))]
    pub fn scroll_with_scroll_to_options(&self, options: &ScrollToOptions) -> Option<Promised<()>> {
        let _ = options;
        match self.absent {}
    }

    /// `Element.scroll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "scroll", promise))]
    pub fn scroll_with_unrestricted_double_and_unrestricted_double(
        &self,
        x: f64,
        y: f64,
    ) -> Option<Promised<()>> {
        let _ = (x, y);
        match self.absent {}
    }

    /// `Element.scrollTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "scrollTo", throws, promise))]
    pub fn scroll_to(&self) -> Option<Promised<Result<(), JsError>>> {
        match self.absent {}
    }
}
