// What `css-anchor-position` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CssPositionTryDescriptors {
    /// `CSSPositionTryDescriptors.marginInlineEnd`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryDescriptors.marginInlineEnd`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "marginInlineEnd"))]
    pub fn margin_inline_end(&self) -> String {
        match self.absent {}
    }

    /// `CSSPositionTryDescriptors.marginInlineEnd`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryDescriptors.marginInlineEnd`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "marginInlineEnd"))]
    pub fn set_margin_inline_end(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSPositionTryDescriptors.inset`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryDescriptors.inset`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "inset"))]
    pub fn inset(&self) -> String {
        match self.absent {}
    }

    /// `CSSPositionTryDescriptors.inset`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryDescriptors.inset`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "inset"))]
    pub fn set_inset(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSPositionTryDescriptors.insetBlock`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryDescriptors.insetBlock`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "insetBlock"))]
    pub fn inset_block(&self) -> String {
        match self.absent {}
    }

    /// `CSSPositionTryDescriptors.insetBlock`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryDescriptors.insetBlock`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "insetBlock"))]
    pub fn set_inset_block(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSPositionTryDescriptors.insetBlockStart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryDescriptors.insetBlockStart`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "insetBlockStart"))]
    pub fn inset_block_start(&self) -> String {
        match self.absent {}
    }

    /// `CSSPositionTryDescriptors.insetBlockStart`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryDescriptors.insetBlockStart`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "insetBlockStart"))]
    pub fn set_inset_block_start(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSPositionTryDescriptors.insetBlockEnd`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryDescriptors.insetBlockEnd`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "insetBlockEnd"))]
    pub fn inset_block_end(&self) -> String {
        match self.absent {}
    }

    /// `CSSPositionTryDescriptors.insetBlockEnd`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryDescriptors.insetBlockEnd`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "insetBlockEnd"))]
    pub fn set_inset_block_end(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
