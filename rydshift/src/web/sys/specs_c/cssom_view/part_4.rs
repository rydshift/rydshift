// What `cssom-view` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Element {
    /// `Element.scrollHeight`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "scrollHeight"))]
    pub fn scroll_height(&self) -> i32 {
        match self.absent {}
    }

    /// `Element.clientTop`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "clientTop"))]
    pub fn client_top(&self) -> i32 {
        match self.absent {}
    }

    /// `Element.clientLeft`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "clientLeft"))]
    pub fn client_left(&self) -> i32 {
        match self.absent {}
    }

    /// `Element.clientWidth`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "clientWidth"))]
    pub fn client_width(&self) -> i32 {
        match self.absent {}
    }

    /// `Element.clientHeight`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "clientHeight"))]
    pub fn client_height(&self) -> i32 {
        match self.absent {}
    }

    /// `Element.currentCSSZoom`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.currentCSSZoom`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "currentCSSZoom"))]
    pub fn current_css_zoom(
        &self,
        feature: crate::web::sys::features::ElementCurrentCssZoom,
    ) -> f64 {
        let _ = feature;
        match self.absent {}
    }
}

impl Range {
    /// `Range.getClientRects`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getClientRects"))]
    pub fn get_client_rects(&self) -> DomRectList {
        match self.absent {}
    }

    /// `Range.getBoundingClientRect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getBoundingClientRect"))]
    pub fn get_bounding_client_rect(&self) -> DomRect {
        match self.absent {}
    }
}

impl HtmlElement {
    /// `HTMLElement.offsetParent`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "offsetParent"))]
    pub fn offset_parent(&self) -> Option<Element> {
        match self.absent {}
    }

    /// `HTMLElement.offsetTop`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "offsetTop"))]
    pub fn offset_top(&self) -> i32 {
        match self.absent {}
    }

    /// `HTMLElement.offsetLeft`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "offsetLeft"))]
    pub fn offset_left(&self) -> i32 {
        match self.absent {}
    }

    /// `HTMLElement.offsetWidth`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "offsetWidth"))]
    pub fn offset_width(&self) -> i32 {
        match self.absent {}
    }

    /// `HTMLElement.offsetHeight`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "offsetHeight"))]
    pub fn offset_height(&self) -> i32 {
        match self.absent {}
    }
}

impl HtmlImageElement {
    /// `HTMLImageElement.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> i32 {
        match self.absent {}
    }

    /// `HTMLImageElement.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> i32 {
        match self.absent {}
    }
}

impl Window {
    /// `Window.matchMedia`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "matchMedia"))]
    pub fn match_media(&self, query: &str) -> MediaQueryList {
        let _ = query;
        match self.absent {}
    }

    /// `Window.screen`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "screen", throws))]
    pub fn screen(&self) -> Result<Screen, JsError> {
        match self.absent {}
    }

    /// `Window.visualViewport`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "visualViewport"))]
    pub fn visual_viewport(&self) -> Option<VisualViewport> {
        match self.absent {}
    }

    /// `Window.moveTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "moveTo"))]
    pub fn move_to(&self, x: i32, y: i32) {
        let _ = (x, y);
        match self.absent {}
    }

    /// `Window.moveBy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "moveBy"))]
    pub fn move_by(&self, x: i32, y: i32) {
        let _ = (x, y);
        match self.absent {}
    }

    /// `Window.resizeTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "resizeTo", throws))]
    pub fn resize_to(&self, width: i32, height: i32) -> Result<(), NotAllowedError> {
        let _ = (width, height);
        match self.absent {}
    }

    /// `Window.resizeBy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "resizeBy", throws))]
    pub fn resize_by(&self, x: i32, y: i32) -> Result<(), NotAllowedError> {
        let _ = (x, y);
        match self.absent {}
    }

    /// `Window.innerWidth`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "innerWidth", throws))]
    pub fn inner_width(&self) -> Result<i32, JsError> {
        match self.absent {}
    }

    /// `Window.innerHeight`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "innerHeight", throws))]
    pub fn inner_height(&self) -> Result<i32, JsError> {
        match self.absent {}
    }

    /// `Window.scrollX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "scrollX", throws))]
    pub fn scroll_x(&self) -> Result<f64, JsError> {
        match self.absent {}
    }
}
