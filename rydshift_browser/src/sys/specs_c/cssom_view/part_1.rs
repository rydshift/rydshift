// What `cssom-view` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Element {
    /// `Element.scrollTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "scrollTo", throws, promise))]
    pub fn scroll_to_with_scroll_to_options(
        &self,
        options: &ScrollToOptions,
    ) -> Option<Promised<Result<(), JsError>>> {
        let _ = options;
        match self.absent {}
    }

    /// `Element.scrollTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "scrollTo", throws, promise))]
    pub fn scroll_to_with_unrestricted_double_and_unrestricted_double(
        &self,
        x: f64,
        y: f64,
    ) -> Option<Promised<Result<(), JsError>>> {
        let _ = (x, y);
        match self.absent {}
    }

    /// `Element.scrollBy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "scrollBy", promise))]
    pub fn scroll_by(&self) -> Option<Promised<()>> {
        match self.absent {}
    }

    /// `Element.scrollBy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "scrollBy", promise))]
    pub fn scroll_by_with_scroll_to_options(
        &self,
        options: &ScrollToOptions,
    ) -> Option<Promised<()>> {
        let _ = options;
        match self.absent {}
    }

    /// `Element.scrollBy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "scrollBy", promise))]
    pub fn scroll_by_with_unrestricted_double_and_unrestricted_double(
        &self,
        x: f64,
        y: f64,
    ) -> Option<Promised<()>> {
        let _ = (x, y);
        match self.absent {}
    }

    /// `Element.scrollTop`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "scrollTop"))]
    pub fn scroll_top(&self) -> f64 {
        match self.absent {}
    }

    /// `Element.scrollTop`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "scrollTop"))]
    pub fn set_scroll_top(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.scrollLeft`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "scrollLeft"))]
    pub fn scroll_left(&self) -> f64 {
        match self.absent {}
    }

    /// `Element.scrollLeft`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "scrollLeft"))]
    pub fn set_scroll_left(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.scrollWidth`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "scrollWidth"))]
    pub fn scroll_width(&self) -> i32 {
        match self.absent {}
    }
}

impl Element {
    /// `Element.scrollHeight`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "scrollHeight"))]
    pub fn scroll_height(&self) -> i32 {
        match self.absent {}
    }

    /// `Element.clientTop`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "clientTop"))]
    pub fn client_top(&self) -> i32 {
        match self.absent {}
    }

    /// `Element.clientLeft`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "clientLeft"))]
    pub fn client_left(&self) -> i32 {
        match self.absent {}
    }

    /// `Element.clientWidth`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "clientWidth"))]
    pub fn client_width(&self) -> i32 {
        match self.absent {}
    }

    /// `Element.clientHeight`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "clientHeight"))]
    pub fn client_height(&self) -> i32 {
        match self.absent {}
    }

    /// `Element.currentCSSZoom`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.currentCSSZoom`).
    #[cfg_attr(rydshift, rydshift::host(getter = "currentCSSZoom"))]
    pub fn current_css_zoom(&self, feature: crate::features::ElementCurrentCssZoom) -> f64 {
        let _ = feature;
        match self.absent {}
    }
}

impl Range {
    /// `Range.getClientRects`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getClientRects"))]
    pub fn get_client_rects(&self) -> DomRectList {
        match self.absent {}
    }

    /// `Range.getBoundingClientRect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getBoundingClientRect"))]
    pub fn get_bounding_client_rect(&self) -> DomRect {
        match self.absent {}
    }
}

impl HtmlElement {
    /// `HTMLElement.offsetParent`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "offsetParent"))]
    pub fn offset_parent(&self) -> Option<Element> {
        match self.absent {}
    }

    /// `HTMLElement.offsetTop`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "offsetTop"))]
    pub fn offset_top(&self) -> i32 {
        match self.absent {}
    }

    /// `HTMLElement.offsetLeft`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "offsetLeft"))]
    pub fn offset_left(&self) -> i32 {
        match self.absent {}
    }

    /// `HTMLElement.offsetWidth`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "offsetWidth"))]
    pub fn offset_width(&self) -> i32 {
        match self.absent {}
    }

    /// `HTMLElement.offsetHeight`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "offsetHeight"))]
    pub fn offset_height(&self) -> i32 {
        match self.absent {}
    }
}

impl HtmlImageElement {
    /// `HTMLImageElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "x"))]
    pub fn x(&self) -> i32 {
        match self.absent {}
    }

    /// `HTMLImageElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "y"))]
    pub fn y(&self) -> i32 {
        match self.absent {}
    }
}
