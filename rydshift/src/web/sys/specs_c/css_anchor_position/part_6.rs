// What `css-anchor-position` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CssPositionTryDescriptors {
    /// `CSSPositionTryDescriptors.height`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryDescriptors.height`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> String {
        match self.absent {}
    }

    /// `CSSPositionTryDescriptors.height`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryDescriptors.height`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "height"))]
    pub fn set_height(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSPositionTryDescriptors.minHeight`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryDescriptors.minHeight`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "minHeight"))]
    pub fn min_height(&self) -> String {
        match self.absent {}
    }

    /// `CSSPositionTryDescriptors.minHeight`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryDescriptors.minHeight`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "minHeight"))]
    pub fn set_min_height(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSPositionTryDescriptors.maxHeight`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryDescriptors.maxHeight`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxHeight"))]
    pub fn max_height(&self) -> String {
        match self.absent {}
    }

    /// `CSSPositionTryDescriptors.maxHeight`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryDescriptors.maxHeight`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "maxHeight"))]
    pub fn set_max_height(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSPositionTryDescriptors.blockSize`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryDescriptors.blockSize`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "blockSize"))]
    pub fn block_size(&self) -> String {
        match self.absent {}
    }

    /// `CSSPositionTryDescriptors.blockSize`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryDescriptors.blockSize`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "blockSize"))]
    pub fn set_block_size(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSPositionTryDescriptors.minBlockSize`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryDescriptors.minBlockSize`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "minBlockSize"))]
    pub fn min_block_size(&self) -> String {
        match self.absent {}
    }

    /// `CSSPositionTryDescriptors.minBlockSize`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSPositionTryDescriptors.minBlockSize`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "minBlockSize"))]
    pub fn set_min_block_size(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
