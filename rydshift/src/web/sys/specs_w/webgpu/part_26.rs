// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl GpuQueue {
    /// `GPUQueue.submit`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUQueue.submit`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "submit"))]
    pub fn submit(&self, command_buffers: &[GpuCommandBuffer]) {
        let _ = command_buffers;
        match self.absent {}
    }

    /// `GPUQueue.onSubmittedWorkDone`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUQueue.onSubmittedWorkDone`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "onSubmittedWorkDone", throws, promise)
    )]
    pub fn on_submitted_work_done(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `GPUQueue.writeBuffer`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUQueue.writeBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "writeBuffer", throws))]
    pub fn write_buffer(
        &self,
        buffer: &GpuBuffer,
        buffer_offset: u64,
        data: &[u8],
    ) -> Result<(), JsError> {
        let _ = (buffer, buffer_offset, data);
        match self.absent {}
    }

    /// `GPUQueue.writeBuffer`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUQueue.writeBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "writeBuffer", throws))]
    pub fn write_buffer_with_data_offset(
        &self,
        buffer: &GpuBuffer,
        buffer_offset: u64,
        data: &[u8],
        data_offset: u64,
    ) -> Result<(), JsError> {
        let _ = (buffer, buffer_offset, data, data_offset);
        match self.absent {}
    }

    /// `GPUQueue.writeBuffer`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUQueue.writeBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "writeBuffer", throws))]
    pub fn write_buffer_with_data_offset_and_size(
        &self,
        buffer: &GpuBuffer,
        buffer_offset: u64,
        data: &[u8],
        data_offset: u64,
        size: u64,
    ) -> Result<(), JsError> {
        let _ = (buffer, buffer_offset, data, data_offset, size);
        match self.absent {}
    }

    /// `GPUQueue.writeTexture`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUQueue.writeTexture`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "writeTexture", throws))]
    pub fn write_texture(
        &self,
        destination: &GpuTexelCopyTextureInfo,
        data: &[u8],
        data_layout: &GpuTexelCopyBufferLayout,
        size: GpuExtent3D,
    ) -> Result<(), JsError> {
        let _ = (destination, data, data_layout, size);
        match self.absent {}
    }

    /// `GPUQueue.copyExternalImageToTexture`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUQueue.copyExternalImageToTexture`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "copyExternalImageToTexture", throws)
    )]
    pub fn copy_external_image_to_texture(
        &self,
        source: &GpuCopyExternalImageSourceInfo,
        destination: &GpuCopyExternalImageDestInfo,
        copy_size: GpuExtent3D,
    ) -> Result<(), JsError> {
        let _ = (source, destination, copy_size);
        match self.absent {}
    }

    /// `GPUQueue.label`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUQueue.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `GPUQueue.label`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUQueue.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "label"))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `GPUQuerySet`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUQuerySet).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUQuerySet`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPUQuerySet"))]
pub struct GpuQuerySet {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GpuQuerySet {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuQuerySet {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuQuerySet {}

impl Handle for GpuQuerySet {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuQuerySet {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUQuerySet"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
