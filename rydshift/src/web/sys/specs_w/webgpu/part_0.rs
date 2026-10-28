// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.gpu`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Navigator.gpu`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "gpu"))]
    pub fn gpu(&self, feature: crate::web::sys::features::NavigatorGpu) -> Gpu {
        let _ = feature;
        match self.absent {}
    }
}

impl WorkerNavigator {
    /// `WorkerNavigator.gpu`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.WorkerNavigator.gpu`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "gpu"))]
    pub fn gpu(&self, feature: crate::web::sys::features::WorkerNavigatorGpu) -> Gpu {
        let _ = feature;
        match self.absent {}
    }
}

/// `GPUSupportedLimits`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUSupportedLimits).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPUSupportedLimits"))]
pub struct GpuSupportedLimits {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GpuSupportedLimits {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuSupportedLimits {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuSupportedLimits {}

impl Handle for GpuSupportedLimits {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuSupportedLimits {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUSupportedLimits"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GpuSupportedLimits {
    /// `GPUSupportedLimits.maxTextureDimension1D`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxTextureDimension1D`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxTextureDimension1D"))]
    pub fn max_texture_dimension_1_d(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxTextureDimension2D`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxTextureDimension2D`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxTextureDimension2D"))]
    pub fn max_texture_dimension_2_d(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxTextureDimension3D`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxTextureDimension3D`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxTextureDimension3D"))]
    pub fn max_texture_dimension_3_d(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxTextureArrayLayers`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxTextureArrayLayers`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxTextureArrayLayers"))]
    pub fn max_texture_array_layers(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxBindGroups`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxBindGroups`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxBindGroups"))]
    pub fn max_bind_groups(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxBindGroupsPlusVertexBuffers`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxBindGroupsPlusVertexBuffers`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(getter = "maxBindGroupsPlusVertexBuffers")
    )]
    pub fn max_bind_groups_plus_vertex_buffers(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxImmediateSize`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxImmediateSize`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxImmediateSize"))]
    pub fn max_immediate_size(
        &self,
        feature: crate::web::sys::features::GpuSupportedLimitsMaxImmediateSize,
    ) -> u32 {
        let _ = feature;
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxBindingsPerBindGroup`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxBindingsPerBindGroup`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxBindingsPerBindGroup"))]
    pub fn max_bindings_per_bind_group(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxDynamicUniformBuffersPerPipelineLayout`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxDynamicUniformBuffersPerPipelineLayout`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(getter = "maxDynamicUniformBuffersPerPipelineLayout")
    )]
    pub fn max_dynamic_uniform_buffers_per_pipeline_layout(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxDynamicStorageBuffersPerPipelineLayout`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxDynamicStorageBuffersPerPipelineLayout`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(getter = "maxDynamicStorageBuffersPerPipelineLayout")
    )]
    pub fn max_dynamic_storage_buffers_per_pipeline_layout(&self) -> u32 {
        match self.absent {}
    }
}
