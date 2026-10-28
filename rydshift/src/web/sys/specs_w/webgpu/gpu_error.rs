// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `GPUError`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUError).
/// Shipped by Blink, not by every engine (browser-compat-data `api.GPUError`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPUError"))]
pub struct GpuError {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GpuError {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuError {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuError {}

impl Handle for GpuError {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuError {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUError"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GpuError {
    /// `GPUError.message`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.GPUError.message`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "message"))]
    pub fn message(&self) -> String {
        match self.absent {}
    }
}

/// `GPUValidationError`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUValidationError).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUValidationError`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPUValidationError"))]
pub struct GpuValidationError {
    pub(in crate::web::sys) parent: GpuError,
}

impl std::ops::Deref for GpuValidationError {
    type Target = GpuError;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &GpuError {
        &self.parent
    }
}

impl Clone for GpuValidationError {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuValidationError {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuValidationError {}

impl Handle for GpuValidationError {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuValidationError {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUValidationError"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GpuValidationError {
    /// `new GPUValidationError(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUValidationError.GPUValidationError`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "GPUValidationError", throws)
    )]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::GpuValidationError,
        message: &str,
    ) -> Result<GpuValidationError, JsError> {
        let _ = (feature, message);
        match scope.absent {}
    }
}

/// `GPUOutOfMemoryError`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUOutOfMemoryError).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUOutOfMemoryError`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPUOutOfMemoryError"))]
pub struct GpuOutOfMemoryError {
    pub(in crate::web::sys) parent: GpuError,
}

impl std::ops::Deref for GpuOutOfMemoryError {
    type Target = GpuError;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &GpuError {
        &self.parent
    }
}

impl Clone for GpuOutOfMemoryError {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuOutOfMemoryError {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuOutOfMemoryError {}

impl Handle for GpuOutOfMemoryError {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuOutOfMemoryError {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUOutOfMemoryError"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GpuOutOfMemoryError {
    /// `new GPUOutOfMemoryError(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUOutOfMemoryError.GPUOutOfMemoryError`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "GPUOutOfMemoryError", throws)
    )]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::GpuOutOfMemoryError,
        message: &str,
    ) -> Result<GpuOutOfMemoryError, JsError> {
        let _ = (feature, message);
        match scope.absent {}
    }
}
