// What `fenced-frame` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HTMLFencedFrameElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLFencedFrameElement).
/// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLFencedFrameElement`).
#[cfg_attr(rydshift, rydshift::host(interface = "HTMLFencedFrameElement"))]
pub struct HtmlFencedFrameElement {
    pub(in crate::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlFencedFrameElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlFencedFrameElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlFencedFrameElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlFencedFrameElement {}

impl Handle for HtmlFencedFrameElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlFencedFrameElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "HTMLFencedFrameElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlFencedFrameElement {
    /// `HTMLFencedFrameElement.config`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLFencedFrameElement.config`).
    #[cfg_attr(rydshift, rydshift::host(getter = "config"))]
    pub fn config(&self) -> Option<FencedFrameConfig> {
        match self.absent {}
    }

    /// `HTMLFencedFrameElement.config`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLFencedFrameElement.config`).
    #[cfg_attr(rydshift, rydshift::host(setter = "config", throws))]
    pub fn set_config(&self, value: Option<&FencedFrameConfig>) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFencedFrameElement.width`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLFencedFrameElement.width`).
    #[cfg_attr(rydshift, rydshift::host(getter = "width"))]
    pub fn width(&self) -> String {
        match self.absent {}
    }

    /// `HTMLFencedFrameElement.width`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLFencedFrameElement.width`).
    #[cfg_attr(rydshift, rydshift::host(setter = "width"))]
    pub fn set_width(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFencedFrameElement.height`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLFencedFrameElement.height`).
    #[cfg_attr(rydshift, rydshift::host(getter = "height"))]
    pub fn height(&self) -> String {
        match self.absent {}
    }

    /// `HTMLFencedFrameElement.height`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLFencedFrameElement.height`).
    #[cfg_attr(rydshift, rydshift::host(setter = "height"))]
    pub fn set_height(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLFencedFrameElement.sandbox`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLFencedFrameElement.sandbox`).
    #[cfg_attr(rydshift, rydshift::host(getter = "sandbox"))]
    pub fn sandbox(&self) -> DomTokenList {
        match self.absent {}
    }

    /// `HTMLFencedFrameElement.allow`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLFencedFrameElement.allow`).
    #[cfg_attr(rydshift, rydshift::host(getter = "allow"))]
    pub fn allow(&self) -> String {
        match self.absent {}
    }

    /// `HTMLFencedFrameElement.allow`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLFencedFrameElement.allow`).
    #[cfg_attr(rydshift, rydshift::host(setter = "allow"))]
    pub fn set_allow(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `FencedFrameConfig`: [MDN](https://developer.mozilla.org/docs/Web/API/FencedFrameConfig).
/// Shipped by Blink, not by every engine (browser-compat-data `api.FencedFrameConfig`).
#[cfg_attr(rydshift, rydshift::host(interface = "FencedFrameConfig"))]
pub struct FencedFrameConfig {
    pub(in crate::sys) absent: Absent,
}

impl Clone for FencedFrameConfig {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FencedFrameConfig {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FencedFrameConfig {}

impl Handle for FencedFrameConfig {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FencedFrameConfig {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "FencedFrameConfig"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `Fence`: [MDN](https://developer.mozilla.org/docs/Web/API/Fence).
/// Shipped by Blink, not by every engine (browser-compat-data `api.Fence`).
#[cfg_attr(rydshift, rydshift::host(interface = "Fence"))]
pub struct Fence {
    pub(in crate::sys) absent: Absent,
}

impl Clone for Fence {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Fence {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Fence {}

impl Handle for Fence {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Fence {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Fence"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
