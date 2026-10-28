// What `webxrlayers` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrWebGlSubImage {
    /// `XRWebGLSubImage.colorTexture`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLSubImage.colorTexture`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "colorTexture"))]
    pub fn color_texture(&self) -> WebGlTexture {
        match self.absent {}
    }

    /// `XRWebGLSubImage.depthStencilTexture`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLSubImage.depthStencilTexture`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "depthStencilTexture"))]
    pub fn depth_stencil_texture(&self) -> Option<WebGlTexture> {
        match self.absent {}
    }

    /// `XRWebGLSubImage.motionVectorTexture`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLSubImage.motionVectorTexture`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "motionVectorTexture"))]
    pub fn motion_vector_texture(&self) -> Option<WebGlTexture> {
        match self.absent {}
    }

    /// `XRWebGLSubImage.imageIndex`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLSubImage.imageIndex`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "imageIndex"))]
    pub fn image_index(&self) -> Option<u32> {
        match self.absent {}
    }

    /// `XRWebGLSubImage.colorTextureWidth`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLSubImage.colorTextureWidth`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "colorTextureWidth"))]
    pub fn color_texture_width(&self) -> u32 {
        match self.absent {}
    }

    /// `XRWebGLSubImage.colorTextureHeight`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLSubImage.colorTextureHeight`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "colorTextureHeight"))]
    pub fn color_texture_height(&self) -> u32 {
        match self.absent {}
    }

    /// `XRWebGLSubImage.depthStencilTextureWidth`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLSubImage.depthStencilTextureWidth`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "depthStencilTextureWidth"))]
    pub fn depth_stencil_texture_width(&self) -> Option<u32> {
        match self.absent {}
    }

    /// `XRWebGLSubImage.depthStencilTextureHeight`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLSubImage.depthStencilTextureHeight`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "depthStencilTextureHeight"))]
    pub fn depth_stencil_texture_height(&self) -> Option<u32> {
        match self.absent {}
    }
}

/// `XRWebGLBinding`: [MDN](https://developer.mozilla.org/docs/Web/API/XRWebGLBinding).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRWebGLBinding"))]
pub struct XrWebGlBinding {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for XrWebGlBinding {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrWebGlBinding {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrWebGlBinding {}

impl Handle for XrWebGlBinding {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrWebGlBinding {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRWebGLBinding"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
