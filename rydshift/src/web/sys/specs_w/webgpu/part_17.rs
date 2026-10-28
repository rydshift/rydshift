// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl GpuComputePassEncoder {
    /// `GPUComputePassEncoder.setPipeline`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUComputePassEncoder.setPipeline`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setPipeline"))]
    pub fn set_pipeline(&self, pipeline: &GpuComputePipeline) {
        let _ = pipeline;
        match self.absent {}
    }

    /// `GPUComputePassEncoder.dispatchWorkgroups`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUComputePassEncoder.dispatchWorkgroups`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "dispatchWorkgroups"))]
    pub fn dispatch_workgroups(&self, workgroup_count_x: u32) {
        let _ = workgroup_count_x;
        match self.absent {}
    }

    /// `GPUComputePassEncoder.dispatchWorkgroups`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUComputePassEncoder.dispatchWorkgroups`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "dispatchWorkgroups"))]
    pub fn dispatch_workgroups_with_workgroup_count_y(
        &self,
        workgroup_count_x: u32,
        workgroup_count_y: u32,
    ) {
        let _ = (workgroup_count_x, workgroup_count_y);
        match self.absent {}
    }

    /// `GPUComputePassEncoder.dispatchWorkgroups`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUComputePassEncoder.dispatchWorkgroups`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "dispatchWorkgroups"))]
    pub fn dispatch_workgroups_with_workgroup_count_y_and_workgroup_count_z(
        &self,
        workgroup_count_x: u32,
        workgroup_count_y: u32,
        workgroup_count_z: u32,
    ) {
        let _ = (workgroup_count_x, workgroup_count_y, workgroup_count_z);
        match self.absent {}
    }

    /// `GPUComputePassEncoder.dispatchWorkgroupsIndirect`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUComputePassEncoder.dispatchWorkgroupsIndirect`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "dispatchWorkgroupsIndirect"))]
    pub fn dispatch_workgroups_indirect(&self, indirect_buffer: &GpuBuffer, indirect_offset: u64) {
        let _ = (indirect_buffer, indirect_offset);
        match self.absent {}
    }

    /// `GPUComputePassEncoder.end`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUComputePassEncoder.end`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "end"))]
    pub fn end(&self) {
        match self.absent {}
    }

    /// `GPUComputePassEncoder.label`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUComputePassEncoder.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `GPUComputePassEncoder.label`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUComputePassEncoder.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "label"))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `GPUComputePassEncoder.pushDebugGroup`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUComputePassEncoder.pushDebugGroup`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "pushDebugGroup"))]
    pub fn push_debug_group(&self, group_label: &str) {
        let _ = group_label;
        match self.absent {}
    }

    /// `GPUComputePassEncoder.popDebugGroup`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUComputePassEncoder.popDebugGroup`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "popDebugGroup"))]
    pub fn pop_debug_group(&self) {
        match self.absent {}
    }
}
