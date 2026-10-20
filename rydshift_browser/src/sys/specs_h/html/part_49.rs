// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmliFrameElement {
    /// `HTMLIFrameElement.allowFullscreen`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.allowFullscreen`).
    #[cfg_attr(rydshift, rydshift::host(setter = "allowFullscreen"))]
    pub fn set_allow_fullscreen(
        &self,
        feature: crate::features::HtmliFrameElementAllowFullscreen,
        value: bool,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLIFrameElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "width"))]
    pub fn width(&self) -> String {
        match self.absent {}
    }

    /// `HTMLIFrameElement.width`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "width"))]
    pub fn set_width(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLIFrameElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "height"))]
    pub fn height(&self) -> String {
        match self.absent {}
    }

    /// `HTMLIFrameElement.height`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "height"))]
    pub fn set_height(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLIFrameElement.referrerPolicy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "referrerPolicy"))]
    pub fn referrer_policy(&self) -> String {
        match self.absent {}
    }

    /// `HTMLIFrameElement.referrerPolicy`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "referrerPolicy"))]
    pub fn set_referrer_policy(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLIFrameElement.loading`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "loading"))]
    pub fn loading(&self) -> String {
        match self.absent {}
    }

    /// `HTMLIFrameElement.loading`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "loading"))]
    pub fn set_loading(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLIFrameElement.contentDocument`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "contentDocument"))]
    pub fn content_document(&self) -> Option<Document> {
        match self.absent {}
    }
}

impl HtmliFrameElement {
    /// `HTMLIFrameElement.getSVGDocument`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getSVGDocument", throws))]
    pub fn get_svg_document(&self) -> Result<Option<Document>, JsError> {
        match self.absent {}
    }

    /// `HTMLIFrameElement.align`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.align`).
    #[cfg_attr(rydshift, rydshift::host(getter = "align"))]
    pub fn align(&self) -> String {
        match self.absent {}
    }

    /// `HTMLIFrameElement.align`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.align`).
    #[cfg_attr(rydshift, rydshift::host(setter = "align"))]
    pub fn set_align(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLIFrameElement.scrolling`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.scrolling`).
    #[cfg_attr(rydshift, rydshift::host(getter = "scrolling"))]
    pub fn scrolling(&self) -> String {
        match self.absent {}
    }

    /// `HTMLIFrameElement.scrolling`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.scrolling`).
    #[cfg_attr(rydshift, rydshift::host(setter = "scrolling"))]
    pub fn set_scrolling(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLIFrameElement.frameBorder`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.frameBorder`).
    #[cfg_attr(rydshift, rydshift::host(getter = "frameBorder"))]
    pub fn frame_border(&self) -> String {
        match self.absent {}
    }

    /// `HTMLIFrameElement.frameBorder`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.frameBorder`).
    #[cfg_attr(rydshift, rydshift::host(setter = "frameBorder"))]
    pub fn set_frame_border(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLIFrameElement.longDesc`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.longDesc`).
    #[cfg_attr(rydshift, rydshift::host(getter = "longDesc"))]
    pub fn long_desc(&self) -> String {
        match self.absent {}
    }

    /// `HTMLIFrameElement.longDesc`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.longDesc`).
    #[cfg_attr(rydshift, rydshift::host(setter = "longDesc"))]
    pub fn set_long_desc(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLIFrameElement.marginHeight`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLIFrameElement.marginHeight`).
    #[cfg_attr(rydshift, rydshift::host(getter = "marginHeight"))]
    pub fn margin_height(&self) -> String {
        match self.absent {}
    }
}
