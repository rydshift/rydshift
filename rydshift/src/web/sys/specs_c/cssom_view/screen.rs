// What `cssom-view` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `Screen`: [MDN](https://developer.mozilla.org/docs/Web/API/Screen).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Screen"))]
pub struct Screen {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Screen {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Screen {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Screen {}

impl Handle for Screen {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Screen {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Screen"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Screen {
    /// `Screen.availWidth`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "availWidth", throws))]
    pub fn avail_width(&self) -> Result<i32, JsError> {
        match self.absent {}
    }

    /// `Screen.availHeight`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "availHeight", throws))]
    pub fn avail_height(&self) -> Result<i32, JsError> {
        match self.absent {}
    }

    /// `Screen.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width", throws))]
    pub fn width(&self) -> Result<i32, JsError> {
        match self.absent {}
    }

    /// `Screen.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height", throws))]
    pub fn height(&self) -> Result<i32, JsError> {
        match self.absent {}
    }

    /// `Screen.colorDepth`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "colorDepth", throws))]
    pub fn color_depth(&self) -> Result<u32, JsError> {
        match self.absent {}
    }

    /// `Screen.pixelDepth`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pixelDepth", throws))]
    pub fn pixel_depth(&self) -> Result<u32, JsError> {
        match self.absent {}
    }
}

/// `CaretPosition`: [MDN](https://developer.mozilla.org/docs/Web/API/CaretPosition).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CaretPosition`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CaretPosition"))]
pub struct CaretPosition {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for CaretPosition {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CaretPosition {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CaretPosition {}

impl Handle for CaretPosition {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CaretPosition {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CaretPosition"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CaretPosition {
    /// `CaretPosition.offsetNode`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CaretPosition.offsetNode`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "offsetNode"))]
    pub fn offset_node(&self) -> Node {
        match self.absent {}
    }

    /// `CaretPosition.offset`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CaretPosition.offset`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "offset"))]
    pub fn offset(&self) -> u32 {
        match self.absent {}
    }

    /// `CaretPosition.getClientRect`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CaretPosition.getClientRect`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getClientRect"))]
    pub fn get_client_rect(
        &self,
        feature: crate::web::sys::features::CaretPositionGetClientRect,
    ) -> Option<DomRect> {
        let _ = feature;
        match self.absent {}
    }
}

/// `VisualViewport`: [MDN](https://developer.mozilla.org/docs/Web/API/VisualViewport).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "VisualViewport"))]
pub struct VisualViewport {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for VisualViewport {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for VisualViewport {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for VisualViewport {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for VisualViewport {}

impl Handle for VisualViewport {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for VisualViewport {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "VisualViewport"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
