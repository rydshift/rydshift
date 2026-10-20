// What `cssom-view` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Window {
    /// `Window.matchMedia`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "matchMedia"))]
    pub fn match_media(&self, query: &str) -> MediaQueryList {
        let _ = query;
        match self.absent {}
    }

    /// `Window.screen`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "screen", throws))]
    pub fn screen(&self) -> Result<Screen, JsError> {
        match self.absent {}
    }

    /// `Window.visualViewport`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "visualViewport"))]
    pub fn visual_viewport(&self) -> Option<VisualViewport> {
        match self.absent {}
    }

    /// `Window.moveTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "moveTo"))]
    pub fn move_to(&self, x: i32, y: i32) {
        let _ = (x, y);
        match self.absent {}
    }

    /// `Window.moveBy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "moveBy"))]
    pub fn move_by(&self, x: i32, y: i32) {
        let _ = (x, y);
        match self.absent {}
    }

    /// `Window.resizeTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "resizeTo", throws))]
    pub fn resize_to(&self, width: i32, height: i32) -> Result<(), NotAllowedError> {
        let _ = (width, height);
        match self.absent {}
    }

    /// `Window.resizeBy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "resizeBy", throws))]
    pub fn resize_by(&self, x: i32, y: i32) -> Result<(), NotAllowedError> {
        let _ = (x, y);
        match self.absent {}
    }

    /// `Window.innerWidth`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "innerWidth", throws))]
    pub fn inner_width(&self) -> Result<i32, JsError> {
        match self.absent {}
    }

    /// `Window.innerHeight`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "innerHeight", throws))]
    pub fn inner_height(&self) -> Result<i32, JsError> {
        match self.absent {}
    }

    /// `Window.scrollX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "scrollX", throws))]
    pub fn scroll_x(&self) -> Result<f64, JsError> {
        match self.absent {}
    }
}

impl Window {
    /// `Window.scrollY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "scrollY", throws))]
    pub fn scroll_y(&self) -> Result<f64, JsError> {
        match self.absent {}
    }

    /// `Window.scroll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "scroll", promise))]
    pub fn scroll(&self) -> Option<Promised<()>> {
        match self.absent {}
    }

    /// `Window.scroll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "scroll", promise))]
    pub fn scroll_with_scroll_to_options(&self, options: &ScrollToOptions) -> Option<Promised<()>> {
        let _ = options;
        match self.absent {}
    }

    /// `Window.scroll`.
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

    /// `Window.scrollTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "scrollTo", throws, promise))]
    pub fn scroll_to(&self) -> Option<Promised<Result<(), JsError>>> {
        match self.absent {}
    }

    /// `Window.scrollTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "scrollTo", throws, promise))]
    pub fn scroll_to_with_scroll_to_options(
        &self,
        options: &ScrollToOptions,
    ) -> Option<Promised<Result<(), JsError>>> {
        let _ = options;
        match self.absent {}
    }

    /// `Window.scrollTo`.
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

    /// `Window.scrollBy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "scrollBy", promise))]
    pub fn scroll_by(&self) -> Option<Promised<()>> {
        match self.absent {}
    }

    /// `Window.scrollBy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "scrollBy", promise))]
    pub fn scroll_by_with_scroll_to_options(
        &self,
        options: &ScrollToOptions,
    ) -> Option<Promised<()>> {
        let _ = options;
        match self.absent {}
    }

    /// `Window.scrollBy`.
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
}
