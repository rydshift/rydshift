// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `HTMLCanvasElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLCanvasElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLCanvasElement"))]
pub struct HtmlCanvasElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlCanvasElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlCanvasElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlCanvasElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlCanvasElement {}

impl Handle for HtmlCanvasElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlCanvasElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLCanvasElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlCanvasElement {
    /// `HTMLCanvasElement.width`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLCanvasElement.width`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "width"))]
    pub fn set_width(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLCanvasElement.height`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> u32 {
        match self.absent {}
    }

    /// `HTMLCanvasElement.height`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "height"))]
    pub fn set_height(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLCanvasElement.getContext`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getContext", throws))]
    pub fn get_context(&self, context_id: &str) -> Result<Option<RenderingContext>, JsError> {
        let _ = context_id;
        match self.absent {}
    }

    /// `HTMLCanvasElement.getContext`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getContext", throws))]
    pub fn get_context_with_options(
        &self,
        context_id: &str,
        options: &JsValue,
    ) -> Result<Option<RenderingContext>, JsError> {
        let _ = (context_id, options);
        match self.absent {}
    }

    /// `HTMLCanvasElement.toDataURL`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toDataURL", throws))]
    pub fn to_data_url(&self) -> Result<String, SecurityError> {
        match self.absent {}
    }

    /// `HTMLCanvasElement.toDataURL`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toDataURL", throws))]
    pub fn to_data_url_with_type(&self, type_: &str) -> Result<String, SecurityError> {
        let _ = type_;
        match self.absent {}
    }

    /// `HTMLCanvasElement.toDataURL`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toDataURL", throws))]
    pub fn to_data_url_with_type_and_quality(
        &self,
        type_: &str,
        quality: &JsValue,
    ) -> Result<String, SecurityError> {
        let _ = (type_, quality);
        match self.absent {}
    }

    /// `HTMLCanvasElement.toBlob`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toBlob", throws))]
    pub fn to_blob(&self, callback: &JsFunction) -> Result<(), SecurityError> {
        let _ = callback;
        match self.absent {}
    }
}

impl HtmlCanvasElement {
    /// `HTMLCanvasElement.toBlob`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toBlob", throws))]
    pub fn to_blob_with_type(
        &self,
        callback: &JsFunction,
        type_: &str,
    ) -> Result<(), SecurityError> {
        let _ = (callback, type_);
        match self.absent {}
    }

    /// `HTMLCanvasElement.toBlob`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toBlob", throws))]
    pub fn to_blob_with_type_and_quality(
        &self,
        callback: &JsFunction,
        type_: &str,
        quality: &JsValue,
    ) -> Result<(), SecurityError> {
        let _ = (callback, type_, quality);
        match self.absent {}
    }

    /// `HTMLCanvasElement.transferControlToOffscreen`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "transferControlToOffscreen", throws)
    )]
    pub fn transfer_control_to_offscreen(&self) -> Result<OffscreenCanvas, InvalidStateError> {
        match self.absent {}
    }
}

/// `CanvasRenderingContext2D`: [MDN](https://developer.mozilla.org/docs/Web/API/CanvasRenderingContext2D).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CanvasRenderingContext2D"))]
pub struct CanvasRenderingContext2D {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for CanvasRenderingContext2D {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CanvasRenderingContext2D {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CanvasRenderingContext2D {}

impl Handle for CanvasRenderingContext2D {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CanvasRenderingContext2D {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CanvasRenderingContext2D"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
