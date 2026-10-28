// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlImageElement {
    /// `HTMLImageElement.alt`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "alt"))]
    pub fn alt(&self) -> String {
        match self.absent {}
    }

    /// `HTMLImageElement.alt`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "alt"))]
    pub fn set_alt(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLImageElement.src`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "src"))]
    pub fn src(&self) -> String {
        match self.absent {}
    }

    /// `HTMLImageElement.src`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "src"))]
    pub fn set_src(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLImageElement.srcset`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "srcset"))]
    pub fn srcset(&self) -> String {
        match self.absent {}
    }

    /// `HTMLImageElement.srcset`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "srcset"))]
    pub fn set_srcset(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLImageElement.sizes`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sizes"))]
    pub fn sizes(&self) -> String {
        match self.absent {}
    }

    /// `HTMLImageElement.sizes`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "sizes"))]
    pub fn set_sizes(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLImageElement.crossOrigin`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "crossOrigin"))]
    pub fn cross_origin(&self) -> Option<String> {
        match self.absent {}
    }

    /// `HTMLImageElement.crossOrigin`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "crossOrigin"))]
    pub fn set_cross_origin(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}

impl HtmlImageElement {
    /// `HTMLImageElement.useMap`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "useMap"))]
    pub fn use_map(&self) -> String {
        match self.absent {}
    }

    /// `HTMLImageElement.useMap`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "useMap"))]
    pub fn set_use_map(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLImageElement.isMap`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "isMap"))]
    pub fn is_map(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLImageElement.isMap`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "isMap"))]
    pub fn set_is_map(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLImageElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLImageElement.width`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "width"))]
    pub fn set_width(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLImageElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLImageElement.height`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "height"))]
    pub fn set_height(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLImageElement.naturalWidth`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "naturalWidth"))]
    pub fn natural_width(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLImageElement.naturalHeight`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "naturalHeight"))]
    pub fn natural_height(&self) -> u32 {
        match self.absent {}
    }
}
