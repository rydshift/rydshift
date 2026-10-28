// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlObjectElement {
    /// `HTMLObjectElement.align`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLObjectElement.align`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "align"))]
    pub fn set_align(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLObjectElement.archive`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLObjectElement.archive`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "archive"))]
    pub fn archive(&self) -> String {
        match self.absent {}
    }

    /// `HTMLObjectElement.archive`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLObjectElement.archive`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "archive"))]
    pub fn set_archive(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLObjectElement.code`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLObjectElement.code`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "code"))]
    pub fn code(&self) -> String {
        match self.absent {}
    }

    /// `HTMLObjectElement.code`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLObjectElement.code`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "code"))]
    pub fn set_code(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLObjectElement.declare`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLObjectElement.declare`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "declare"))]
    pub fn declare(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLObjectElement.declare`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLObjectElement.declare`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "declare"))]
    pub fn set_declare(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLObjectElement.hspace`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLObjectElement.hspace`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hspace"))]
    pub fn hspace(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLObjectElement.hspace`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLObjectElement.hspace`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "hspace"))]
    pub fn set_hspace(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLObjectElement.standby`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLObjectElement.standby`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "standby"))]
    pub fn standby(&self) -> String {
        match self.absent {}
    }
}
