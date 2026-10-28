// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl GpuRenderBundleEncoder {
    /// `GPURenderBundleEncoder.setImmediates`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.setImmediates`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setImmediates", throws))]
    pub fn set_immediates(
        &self,
        feature: crate::web::sys::features::GpuRenderBundleEncoderSetImmediates,
        range_offset: u32,
        data: &[u8],
    ) -> Result<(), JsError> {
        let _ = (feature, range_offset, data);
        match self.absent {}
    }

    /// `GPURenderBundleEncoder.setImmediates`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.setImmediates`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setImmediates", throws))]
    pub fn set_immediates_with_data_offset(
        &self,
        feature: crate::web::sys::features::GpuRenderBundleEncoderSetImmediates,
        range_offset: u32,
        data: &[u8],
        data_offset: u64,
    ) -> Result<(), JsError> {
        let _ = (feature, range_offset, data, data_offset);
        match self.absent {}
    }

    /// `GPURenderBundleEncoder.setImmediates`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.setImmediates`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setImmediates", throws))]
    pub fn set_immediates_with_data_offset_and_data_size(
        &self,
        feature: crate::web::sys::features::GpuRenderBundleEncoderSetImmediates,
        range_offset: u32,
        data: &[u8],
        data_offset: u64,
        data_size: u64,
    ) -> Result<(), JsError> {
        let _ = (feature, range_offset, data, data_offset, data_size);
        match self.absent {}
    }

    /// `GPURenderBundleEncoder.setPipeline`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.setPipeline`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setPipeline"))]
    pub fn set_pipeline(&self, pipeline: &GpuRenderPipeline) {
        let _ = pipeline;
        match self.absent {}
    }

    /// `GPURenderBundleEncoder.setIndexBuffer`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.setIndexBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setIndexBuffer"))]
    pub fn set_index_buffer(&self, buffer: &GpuBuffer, index_format: GpuIndexFormat) {
        let _ = (buffer, index_format);
        match self.absent {}
    }

    /// `GPURenderBundleEncoder.setIndexBuffer`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.setIndexBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setIndexBuffer"))]
    pub fn set_index_buffer_with_offset(
        &self,
        buffer: &GpuBuffer,
        index_format: GpuIndexFormat,
        offset: u64,
    ) {
        let _ = (buffer, index_format, offset);
        match self.absent {}
    }

    /// `GPURenderBundleEncoder.setIndexBuffer`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.setIndexBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setIndexBuffer"))]
    pub fn set_index_buffer_with_offset_and_size(
        &self,
        buffer: &GpuBuffer,
        index_format: GpuIndexFormat,
        offset: u64,
        size: u64,
    ) {
        let _ = (buffer, index_format, offset, size);
        match self.absent {}
    }

    /// `GPURenderBundleEncoder.setVertexBuffer`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.setVertexBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setVertexBuffer"))]
    pub fn set_vertex_buffer(&self, slot: u32, buffer: Option<&GpuBuffer>) {
        let _ = (slot, buffer);
        match self.absent {}
    }

    /// `GPURenderBundleEncoder.setVertexBuffer`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.setVertexBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setVertexBuffer"))]
    pub fn set_vertex_buffer_with_offset(
        &self,
        slot: u32,
        buffer: Option<&GpuBuffer>,
        offset: u64,
    ) {
        let _ = (slot, buffer, offset);
        match self.absent {}
    }

    /// `GPURenderBundleEncoder.setVertexBuffer`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderBundleEncoder.setVertexBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setVertexBuffer"))]
    pub fn set_vertex_buffer_with_offset_and_size(
        &self,
        slot: u32,
        buffer: Option<&GpuBuffer>,
        offset: u64,
        size: u64,
    ) {
        let _ = (slot, buffer, offset, size);
        match self.absent {}
    }
}
