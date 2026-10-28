// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlFrameElement {
    /// `HTMLFrameElement.name`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameElement.name`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `HTMLFrameElement.name`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameElement.name`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "name"))]
    pub fn set_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFrameElement.scrolling`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameElement.scrolling`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "scrolling"))]
    pub fn scrolling(&self) -> String {
        match self.absent {}
    }

    /// `HTMLFrameElement.scrolling`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameElement.scrolling`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "scrolling"))]
    pub fn set_scrolling(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFrameElement.src`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameElement.src`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "src"))]
    pub fn src(&self) -> String {
        match self.absent {}
    }

    /// `HTMLFrameElement.src`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameElement.src`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "src"))]
    pub fn set_src(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFrameElement.frameBorder`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameElement.frameBorder`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "frameBorder"))]
    pub fn frame_border(&self) -> String {
        match self.absent {}
    }

    /// `HTMLFrameElement.frameBorder`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameElement.frameBorder`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "frameBorder"))]
    pub fn set_frame_border(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFrameElement.longDesc`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameElement.longDesc`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "longDesc"))]
    pub fn long_desc(&self) -> String {
        match self.absent {}
    }

    /// `HTMLFrameElement.longDesc`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameElement.longDesc`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "longDesc"))]
    pub fn set_long_desc(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

impl HtmlFrameElement {
    /// `HTMLFrameElement.noResize`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameElement.noResize`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "noResize"))]
    pub fn no_resize(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLFrameElement.noResize`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameElement.noResize`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "noResize"))]
    pub fn set_no_resize(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFrameElement.contentDocument`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameElement.contentDocument`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "contentDocument"))]
    pub fn content_document(&self) -> Option<Document> {
        match self.absent {}
    }

    /// `HTMLFrameElement.marginHeight`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameElement.marginHeight`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "marginHeight"))]
    pub fn margin_height(&self) -> String {
        match self.absent {}
    }

    /// `HTMLFrameElement.marginHeight`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameElement.marginHeight`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "marginHeight"))]
    pub fn set_margin_height(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFrameElement.marginWidth`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameElement.marginWidth`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "marginWidth"))]
    pub fn margin_width(&self) -> String {
        match self.absent {}
    }

    /// `HTMLFrameElement.marginWidth`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLFrameElement.marginWidth`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "marginWidth"))]
    pub fn set_margin_width(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
