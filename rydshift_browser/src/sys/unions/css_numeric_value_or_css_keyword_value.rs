// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `CssNumericValueOrCssKeywordValue` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum CssNumericValueOrCssKeywordValue {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CSSNumericValue"))]
    CssNumericValue(CssNumericValue),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CSSKeywordValue"))]
    CssKeywordValue(CssKeywordValue),
}

impl From<CssNumericValue> for CssNumericValueOrCssKeywordValue {
    fn from(value: CssNumericValue) -> Self {
        CssNumericValueOrCssKeywordValue::CssNumericValue(value)
    }
}

impl From<CssKeywordValue> for CssNumericValueOrCssKeywordValue {
    fn from(value: CssKeywordValue) -> Self {
        CssNumericValueOrCssKeywordValue::CssKeywordValue(value)
    }
}

/// One of the platform's types the union `StringOrValueSequence` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum StringOrValueSequence {
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Array"))]
    ValueSequence(Vec<CssNumericValueOrCssKeywordValue>),
}

impl From<String> for StringOrValueSequence {
    fn from(value: String) -> Self {
        StringOrValueSequence::String(value)
    }
}

impl From<&str> for StringOrValueSequence {
    fn from(value: &str) -> Self {
        StringOrValueSequence::String(value.to_string())
    }
}

impl From<Vec<CssNumericValueOrCssKeywordValue>> for StringOrValueSequence {
    fn from(value: Vec<CssNumericValueOrCssKeywordValue>) -> Self {
        StringOrValueSequence::ValueSequence(value)
    }
}

/// One of the platform's types the union `GpuBindingResource` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum GpuBindingResource {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "GPUSampler"))]
    GpuSampler(GpuSampler),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "GPUTexture"))]
    GpuTexture(GpuTexture),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "GPUTextureView"))]
    GpuTextureView(GpuTextureView),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "GPUBuffer"))]
    GpuBuffer(GpuBuffer),
    GpuBufferBinding(Box<GpuBufferBinding>),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "GPUExternalTexture"))]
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
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum GpuTextureOrGpuTextureView {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "GPUTexture"))]
    GpuTexture(GpuTexture),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "GPUTextureView"))]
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
