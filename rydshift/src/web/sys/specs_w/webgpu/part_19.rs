// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl GpuRenderPassEncoder {
    /// `GPURenderPassEncoder.setViewport`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.setViewport`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setViewport"))]
    pub fn set_viewport(
        &self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        min_depth: f32,
        max_depth: f32,
    ) {
        let _ = (x, y, width, height, min_depth, max_depth);
        match self.absent {}
    }

    /// `GPURenderPassEncoder.setScissorRect`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.setScissorRect`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setScissorRect"))]
    pub fn set_scissor_rect(&self, x: u32, y: u32, width: u32, height: u32) {
        let _ = (x, y, width, height);
        match self.absent {}
    }

    /// `GPURenderPassEncoder.setBlendConstant`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.setBlendConstant`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setBlendConstant", throws))]
    pub fn set_blend_constant(&self, color: GpuColor) -> Result<(), JsError> {
        let _ = color;
        match self.absent {}
    }

    /// `GPURenderPassEncoder.setStencilReference`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.setStencilReference`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setStencilReference"))]
    pub fn set_stencil_reference(&self, reference: u32) {
        let _ = reference;
        match self.absent {}
    }

    /// `GPURenderPassEncoder.beginOcclusionQuery`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.beginOcclusionQuery`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "beginOcclusionQuery"))]
    pub fn begin_occlusion_query(&self, query_index: u32) {
        let _ = query_index;
        match self.absent {}
    }

    /// `GPURenderPassEncoder.endOcclusionQuery`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.endOcclusionQuery`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "endOcclusionQuery"))]
    pub fn end_occlusion_query(&self) {
        match self.absent {}
    }

    /// `GPURenderPassEncoder.executeBundles`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.executeBundles`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "executeBundles"))]
    pub fn execute_bundles(&self, bundles: &[GpuRenderBundle]) {
        let _ = bundles;
        match self.absent {}
    }

    /// `GPURenderPassEncoder.end`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.end`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "end"))]
    pub fn end(&self) {
        match self.absent {}
    }

    /// `GPURenderPassEncoder.label`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `GPURenderPassEncoder.label`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPURenderPassEncoder.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "label"))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
