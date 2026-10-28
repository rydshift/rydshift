// What `cssom-view` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Element {
    /// `Element.getClientRects`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getClientRects"))]
    pub fn get_client_rects(&self) -> DomRectList {
        match self.absent {}
    }

    /// `Element.getBoundingClientRect`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getBoundingClientRect"))]
    pub fn get_bounding_client_rect(&self) -> DomRect {
        match self.absent {}
    }

    /// `Element.checkVisibility`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "checkVisibility"))]
    pub fn check_visibility(&self) -> bool {
        match self.absent {}
    }

    /// `Element.checkVisibility`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "checkVisibility"))]
    pub fn check_visibility_with_options(&self, options: &CheckVisibilityOptions) -> bool {
        let _ = options;
        match self.absent {}
    }

    /// `Element.scrollIntoView`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scrollIntoView", promise))]
    pub fn scroll_into_view(&self) -> Option<Promised<()>> {
        match self.absent {}
    }

    /// `Element.scrollIntoView`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scrollIntoView", promise))]
    pub fn scroll_into_view_with_arg(
        &self,
        arg: BooleanOrScrollIntoViewOptions,
    ) -> Option<Promised<()>> {
        let _ = arg;
        match self.absent {}
    }

    /// `Element.scroll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scroll", promise))]
    pub fn scroll(&self) -> Option<Promised<()>> {
        match self.absent {}
    }

    /// `Element.scroll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scroll", promise))]
    pub fn scroll_with_scroll_to_options(&self, options: &ScrollToOptions) -> Option<Promised<()>> {
        let _ = options;
        match self.absent {}
    }

    /// `Element.scroll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scroll", promise))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scrollTo", throws, promise))]
    pub fn scroll_to(&self) -> Option<Promised<Result<(), JsError>>> {
        match self.absent {}
    }
}

impl Element {
    /// `Element.scrollTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scrollTo", throws, promise))]
    pub fn scroll_to_with_scroll_to_options(
        &self,
        options: &ScrollToOptions,
    ) -> Option<Promised<Result<(), JsError>>> {
        let _ = options;
        match self.absent {}
    }

    /// `Element.scrollTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scrollTo", throws, promise))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scrollBy", promise))]
    pub fn scroll_by(&self) -> Option<Promised<()>> {
        match self.absent {}
    }

    /// `Element.scrollBy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scrollBy", promise))]
    pub fn scroll_by_with_scroll_to_options(
        &self,
        options: &ScrollToOptions,
    ) -> Option<Promised<()>> {
        let _ = options;
        match self.absent {}
    }

    /// `Element.scrollBy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scrollBy", promise))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "scrollTop"))]
    pub fn scroll_top(&self) -> f64 {
        match self.absent {}
    }

    /// `Element.scrollTop`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "scrollTop"))]
    pub fn set_scroll_top(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.scrollLeft`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "scrollLeft"))]
    pub fn scroll_left(&self) -> f64 {
        match self.absent {}
    }

    /// `Element.scrollLeft`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "scrollLeft"))]
    pub fn set_scroll_left(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `Element.scrollWidth`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "scrollWidth"))]
    pub fn scroll_width(&self) -> i32 {
        match self.absent {}
    }
}
