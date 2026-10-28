// What `cssom-view` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Window {
    /// `Window.scrollY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "scrollY", throws))]
    pub fn scroll_y(&self) -> Result<f64, JsError> {
        match self.absent {}
    }

    /// `Window.scroll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scroll", promise))]
    pub fn scroll(&self) -> Option<Promised<()>> {
        match self.absent {}
    }

    /// `Window.scroll`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scroll", promise))]
    pub fn scroll_with_scroll_to_options(&self, options: &ScrollToOptions) -> Option<Promised<()>> {
        let _ = options;
        match self.absent {}
    }

    /// `Window.scroll`.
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

    /// `Window.scrollTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scrollTo", throws, promise))]
    pub fn scroll_to(&self) -> Option<Promised<Result<(), JsError>>> {
        match self.absent {}
    }

    /// `Window.scrollTo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scrollTo", throws, promise))]
    pub fn scroll_to_with_scroll_to_options(
        &self,
        options: &ScrollToOptions,
    ) -> Option<Promised<Result<(), JsError>>> {
        let _ = options;
        match self.absent {}
    }

    /// `Window.scrollTo`.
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

    /// `Window.scrollBy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scrollBy", promise))]
    pub fn scroll_by(&self) -> Option<Promised<()>> {
        match self.absent {}
    }

    /// `Window.scrollBy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scrollBy", promise))]
    pub fn scroll_by_with_scroll_to_options(
        &self,
        options: &ScrollToOptions,
    ) -> Option<Promised<()>> {
        let _ = options;
        match self.absent {}
    }

    /// `Window.scrollBy`.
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
}

impl Window {
    /// `Window.screenX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "screenX", throws))]
    pub fn screen_x(&self) -> Result<i32, JsError> {
        match self.absent {}
    }

    /// `Window.screenLeft`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "screenLeft"))]
    pub fn screen_left(&self) -> i32 {
        match self.absent {}
    }

    /// `Window.screenY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "screenY", throws))]
    pub fn screen_y(&self) -> Result<i32, JsError> {
        match self.absent {}
    }

    /// `Window.screenTop`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "screenTop"))]
    pub fn screen_top(&self) -> i32 {
        match self.absent {}
    }

    /// `Window.outerWidth`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "outerWidth", throws))]
    pub fn outer_width(&self) -> Result<i32, JsError> {
        match self.absent {}
    }

    /// `Window.outerHeight`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "outerHeight", throws))]
    pub fn outer_height(&self) -> Result<i32, JsError> {
        match self.absent {}
    }

    /// `Window.devicePixelRatio`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Window.devicePixelRatio`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "devicePixelRatio"))]
    pub fn device_pixel_ratio(
        &self,
        feature: crate::web::sys::features::WindowDevicePixelRatio,
    ) -> f64 {
        let _ = feature;
        match self.absent {}
    }
}

impl MouseEvent {
    /// `MouseEvent.pageX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pageX"))]
    pub fn page_x(&self) -> f64 {
        match self.absent {}
    }

    /// `MouseEvent.pageY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pageY"))]
    pub fn page_y(&self) -> f64 {
        match self.absent {}
    }

    /// `MouseEvent.x`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "x"))]
    pub fn x(&self) -> f64 {
        match self.absent {}
    }

    /// `MouseEvent.y`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "y"))]
    pub fn y(&self) -> f64 {
        match self.absent {}
    }

    /// `MouseEvent.offsetX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "offsetX"))]
    pub fn offset_x(&self) -> f64 {
        match self.absent {}
    }

    /// `MouseEvent.offsetY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "offsetY"))]
    pub fn offset_y(&self) -> f64 {
        match self.absent {}
    }
}

/// The dictionary `MediaQueryListEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct MediaQueryListEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "media"))]
    pub media: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "matches"))]
    pub matches: Option<bool>,
}
