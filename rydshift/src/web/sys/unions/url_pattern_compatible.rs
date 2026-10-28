// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `UrlPatternCompatible` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum UrlPatternCompatible {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
    UrlPatternInit(Box<UrlPatternInit>),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "URLPattern"))]
    UrlPattern(UrlPattern),
}

impl From<String> for UrlPatternCompatible {
    fn from(value: String) -> Self {
        UrlPatternCompatible::String(value)
    }
}

impl From<&str> for UrlPatternCompatible {
    fn from(value: &str) -> Self {
        UrlPatternCompatible::String(value.to_string())
    }
}

impl From<UrlPatternInit> for UrlPatternCompatible {
    fn from(value: UrlPatternInit) -> Self {
        UrlPatternCompatible::UrlPatternInit(Box::new(value))
    }
}

impl From<UrlPattern> for UrlPatternCompatible {
    fn from(value: UrlPattern) -> Self {
        UrlPatternCompatible::UrlPattern(value)
    }
}

/// One of the platform's types the union `GpuBindingResource` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum GpuBindingResource {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUSampler"))]
    GpuSampler(GpuSampler),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUTexture"))]
    GpuTexture(GpuTexture),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUTextureView"))]
    GpuTextureView(GpuTextureView),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUBuffer"))]
    GpuBuffer(GpuBuffer),
    GpuBufferBinding(Box<GpuBufferBinding>),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUExternalTexture"))]
    GpuExternalTexture(GpuExternalTexture),
}

impl From<GpuSampler> for GpuBindingResource {
    fn from(value: GpuSampler) -> Self {
        GpuBindingResource::GpuSampler(value)
    }
}

impl From<GpuTexture> for GpuBindingResource {
    fn from(value: GpuTexture) -> Self {
        GpuBindingResource::GpuTexture(value)
    }
}

impl From<GpuTextureView> for GpuBindingResource {
    fn from(value: GpuTextureView) -> Self {
        GpuBindingResource::GpuTextureView(value)
    }
}

impl From<GpuBuffer> for GpuBindingResource {
    fn from(value: GpuBuffer) -> Self {
        GpuBindingResource::GpuBuffer(value)
    }
}

impl From<GpuBufferBinding> for GpuBindingResource {
    fn from(value: GpuBufferBinding) -> Self {
        GpuBindingResource::GpuBufferBinding(Box::new(value))
    }
}

impl From<GpuExternalTexture> for GpuBindingResource {
    fn from(value: GpuExternalTexture) -> Self {
        GpuBindingResource::GpuExternalTexture(value)
    }
}

/// One of the platform's types the union `GpuTextureOrGpuTextureView` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum GpuTextureOrGpuTextureView {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUTexture"))]
    GpuTexture(GpuTexture),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUTextureView"))]
    GpuTextureView(GpuTextureView),
}

impl From<GpuTexture> for GpuTextureOrGpuTextureView {
    fn from(value: GpuTexture) -> Self {
        GpuTextureOrGpuTextureView::GpuTexture(value)
    }
}

impl From<GpuTextureView> for GpuTextureOrGpuTextureView {
    fn from(value: GpuTextureView) -> Self {
        GpuTextureOrGpuTextureView::GpuTextureView(value)
    }
}
