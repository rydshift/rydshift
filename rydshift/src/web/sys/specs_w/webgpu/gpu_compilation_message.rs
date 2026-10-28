// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `GPUCompilationMessage`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUCompilationMessage).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCompilationMessage`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPUCompilationMessage"))]
pub struct GpuCompilationMessage {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GpuCompilationMessage {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuCompilationMessage {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuCompilationMessage {}

impl Handle for GpuCompilationMessage {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuCompilationMessage {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUCompilationMessage"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GpuCompilationMessage {
    /// `GPUCompilationMessage.message`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCompilationMessage.message`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "message"))]
    pub fn message(&self) -> String {
        match self.absent {}
    }

    /// `GPUCompilationMessage.type`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCompilationMessage.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> GpuCompilationMessageType {
        match self.absent {}
    }

    /// `GPUCompilationMessage.lineNum`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCompilationMessage.lineNum`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lineNum"))]
    pub fn line_num(&self) -> u64 {
        match self.absent {}
    }

    /// `GPUCompilationMessage.linePos`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCompilationMessage.linePos`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "linePos"))]
    pub fn line_pos(&self) -> u64 {
        match self.absent {}
    }

    /// `GPUCompilationMessage.offset`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCompilationMessage.offset`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "offset"))]
    pub fn offset(&self) -> u64 {
        match self.absent {}
    }

    /// `GPUCompilationMessage.length`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCompilationMessage.length`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u64 {
        match self.absent {}
    }
}

/// `GPUCompilationInfo`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUCompilationInfo).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCompilationInfo`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPUCompilationInfo"))]
pub struct GpuCompilationInfo {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GpuCompilationInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuCompilationInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuCompilationInfo {}

impl Handle for GpuCompilationInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuCompilationInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUCompilationInfo"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GpuCompilationInfo {
    /// `GPUCompilationInfo.messages`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUCompilationInfo.messages`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "messages"))]
    pub fn messages(&self) -> Vec<GpuCompilationMessage> {
        match self.absent {}
    }
}

/// `GPUPipelineError`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUPipelineError).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUPipelineError`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPUPipelineError"))]
pub struct GpuPipelineError {
    pub(in crate::web::sys) parent: DomException,
}

impl std::ops::Deref for GpuPipelineError {
    type Target = DomException;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &DomException {
        &self.parent
    }
}

impl Clone for GpuPipelineError {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuPipelineError {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuPipelineError {}

impl Handle for GpuPipelineError {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuPipelineError {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUPipelineError"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
