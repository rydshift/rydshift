// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl GpuTexture {
    /// `GPUTexture.createView`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUTexture.createView`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createView", throws))]
    pub fn create_view(&self) -> Result<GpuTextureView, JsError> {
        match self.absent {}
    }

    /// `GPUTexture.createView`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUTexture.createView`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createView", throws))]
    pub fn create_view_with_descriptor(
        &self,
        descriptor: &GpuTextureViewDescriptor,
    ) -> Result<GpuTextureView, JsError> {
        let _ = descriptor;
        match self.absent {}
    }

    /// `GPUTexture.destroy`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUTexture.destroy`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "destroy"))]
    pub fn destroy(&self) {
        match self.absent {}
    }

    /// `GPUTexture.width`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUTexture.width`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "width"))]
    pub fn width(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUTexture.height`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUTexture.height`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "height"))]
    pub fn height(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUTexture.depthOrArrayLayers`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUTexture.depthOrArrayLayers`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "depthOrArrayLayers"))]
    pub fn depth_or_array_layers(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUTexture.mipLevelCount`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUTexture.mipLevelCount`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "mipLevelCount"))]
    pub fn mip_level_count(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUTexture.sampleCount`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUTexture.sampleCount`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sampleCount"))]
    pub fn sample_count(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUTexture.dimension`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUTexture.dimension`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "dimension"))]
    pub fn dimension(&self) -> GpuTextureDimension {
        match self.absent {}
    }

    /// `GPUTexture.format`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUTexture.format`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "format"))]
    pub fn format(&self) -> GpuTextureFormat {
        match self.absent {}
    }
}

impl GpuTexture {
    /// `GPUTexture.usage`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUTexture.usage`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "usage"))]
    pub fn usage(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUTexture.textureBindingViewDimension`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.GPUTexture.textureBindingViewDimension`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "textureBindingViewDimension"))]
    pub fn texture_binding_view_dimension(
        &self,
        feature: crate::web::sys::features::GpuTextureTextureBindingViewDimension,
    ) -> Option<GpuTextureViewDimension> {
        let _ = feature;
        match self.absent {}
    }

    /// `GPUTexture.label`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUTexture.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `GPUTexture.label`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUTexture.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "label"))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `GPUTextureView`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUTextureView).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUTextureView`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPUTextureView"))]
pub struct GpuTextureView {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GpuTextureView {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuTextureView {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuTextureView {}

impl Handle for GpuTextureView {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuTextureView {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUTextureView"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GpuTextureView {
    /// `GPUTextureView.label`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUTextureView.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `GPUTextureView.label`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUTextureView.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "label"))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
