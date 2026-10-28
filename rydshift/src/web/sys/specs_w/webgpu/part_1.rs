// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl GpuSupportedLimits {
    /// `GPUSupportedLimits.maxSampledTexturesPerShaderStage`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxSampledTexturesPerShaderStage`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(getter = "maxSampledTexturesPerShaderStage")
    )]
    pub fn max_sampled_textures_per_shader_stage(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxSamplersPerShaderStage`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxSamplersPerShaderStage`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxSamplersPerShaderStage"))]
    pub fn max_samplers_per_shader_stage(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxStorageBuffersPerShaderStage`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxStorageBuffersPerShaderStage`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(getter = "maxStorageBuffersPerShaderStage")
    )]
    pub fn max_storage_buffers_per_shader_stage(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxStorageBuffersInVertexStage`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxStorageBuffersInVertexStage`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(getter = "maxStorageBuffersInVertexStage")
    )]
    pub fn max_storage_buffers_in_vertex_stage(
        &self,
        feature: crate::web::sys::features::GpuSupportedLimitsMaxStorageBuffersInVertexStage,
    ) -> u32 {
        let _ = feature;
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxStorageBuffersInFragmentStage`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxStorageBuffersInFragmentStage`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(getter = "maxStorageBuffersInFragmentStage")
    )]
    pub fn max_storage_buffers_in_fragment_stage(
        &self,
        feature: crate::web::sys::features::GpuSupportedLimitsMaxStorageBuffersInFragmentStage,
    ) -> u32 {
        let _ = feature;
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxStorageTexturesPerShaderStage`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxStorageTexturesPerShaderStage`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(getter = "maxStorageTexturesPerShaderStage")
    )]
    pub fn max_storage_textures_per_shader_stage(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxStorageTexturesInVertexStage`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxStorageTexturesInVertexStage`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(getter = "maxStorageTexturesInVertexStage")
    )]
    pub fn max_storage_textures_in_vertex_stage(
        &self,
        feature: crate::web::sys::features::GpuSupportedLimitsMaxStorageTexturesInVertexStage,
    ) -> u32 {
        let _ = feature;
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxStorageTexturesInFragmentStage`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxStorageTexturesInFragmentStage`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(getter = "maxStorageTexturesInFragmentStage")
    )]
    pub fn max_storage_textures_in_fragment_stage(
        &self,
        feature: crate::web::sys::features::GpuSupportedLimitsMaxStorageTexturesInFragmentStage,
    ) -> u32 {
        let _ = feature;
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxUniformBuffersPerShaderStage`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxUniformBuffersPerShaderStage`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(getter = "maxUniformBuffersPerShaderStage")
    )]
    pub fn max_uniform_buffers_per_shader_stage(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxUniformBufferBindingSize`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxUniformBufferBindingSize`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxUniformBufferBindingSize"))]
    pub fn max_uniform_buffer_binding_size(&self) -> u64 {
        match self.absent {}
    }
}

impl GpuSupportedLimits {
    /// `GPUSupportedLimits.maxStorageBufferBindingSize`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxStorageBufferBindingSize`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxStorageBufferBindingSize"))]
    pub fn max_storage_buffer_binding_size(&self) -> u64 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.minUniformBufferOffsetAlignment`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.minUniformBufferOffsetAlignment`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(getter = "minUniformBufferOffsetAlignment")
    )]
    pub fn min_uniform_buffer_offset_alignment(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.minStorageBufferOffsetAlignment`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.minStorageBufferOffsetAlignment`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(getter = "minStorageBufferOffsetAlignment")
    )]
    pub fn min_storage_buffer_offset_alignment(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxVertexBuffers`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxVertexBuffers`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxVertexBuffers"))]
    pub fn max_vertex_buffers(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxBufferSize`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxBufferSize`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxBufferSize"))]
    pub fn max_buffer_size(&self) -> u64 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxVertexAttributes`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxVertexAttributes`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxVertexAttributes"))]
    pub fn max_vertex_attributes(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxVertexBufferArrayStride`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxVertexBufferArrayStride`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxVertexBufferArrayStride"))]
    pub fn max_vertex_buffer_array_stride(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxInterStageShaderVariables`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxInterStageShaderVariables`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxInterStageShaderVariables"))]
    pub fn max_inter_stage_shader_variables(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxColorAttachments`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxColorAttachments`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxColorAttachments"))]
    pub fn max_color_attachments(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUSupportedLimits.maxColorAttachmentBytesPerSample`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUSupportedLimits.maxColorAttachmentBytesPerSample`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(getter = "maxColorAttachmentBytesPerSample")
    )]
    pub fn max_color_attachment_bytes_per_sample(&self) -> u32 {
        match self.absent {}
    }
}
