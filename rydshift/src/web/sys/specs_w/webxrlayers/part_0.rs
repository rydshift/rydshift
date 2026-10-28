// What `webxrlayers` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrSession {
    /// `XRSession.maxRenderLayers`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.maxRenderLayers`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxRenderLayers"))]
    pub fn max_render_layers(
        &self,
        feature: crate::web::sys::features::XrSessionMaxRenderLayers,
    ) -> u32 {
        let _ = feature;
        match self.absent {}
    }
}

impl XrRenderState {
    /// `XRRenderState.layers`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRRenderState.layers`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "layers"))]
    pub fn layers(&self, feature: crate::web::sys::features::XrRenderStateLayers) -> Vec<XrLayer> {
        let _ = feature;
        match self.absent {}
    }
}

/// `XRCompositionLayer`: [MDN](https://developer.mozilla.org/docs/Web/API/XRCompositionLayer).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRCompositionLayer`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRCompositionLayer"))]
pub struct XrCompositionLayer {
    pub(in crate::web::sys) parent: XrLayer,
}

impl std::ops::Deref for XrCompositionLayer {
    type Target = XrLayer;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &XrLayer {
        &self.parent
    }
}

impl Clone for XrCompositionLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrCompositionLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrCompositionLayer {}

impl Handle for XrCompositionLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrCompositionLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRCompositionLayer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrCompositionLayer {
    /// `XRCompositionLayer.layout`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCompositionLayer.layout`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "layout"))]
    pub fn layout(&self) -> XrLayerLayout {
        match self.absent {}
    }

    /// `XRCompositionLayer.blendTextureSourceAlpha`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCompositionLayer.blendTextureSourceAlpha`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "blendTextureSourceAlpha"))]
    pub fn blend_texture_source_alpha(&self) -> bool {
        match self.absent {}
    }

    /// `XRCompositionLayer.blendTextureSourceAlpha`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCompositionLayer.blendTextureSourceAlpha`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "blendTextureSourceAlpha"))]
    pub fn set_blend_texture_source_alpha(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `XRCompositionLayer.forceMonoPresentation`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCompositionLayer.forceMonoPresentation`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "forceMonoPresentation"))]
    pub fn force_mono_presentation(&self) -> bool {
        match self.absent {}
    }

    /// `XRCompositionLayer.forceMonoPresentation`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCompositionLayer.forceMonoPresentation`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "forceMonoPresentation"))]
    pub fn set_force_mono_presentation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `XRCompositionLayer.opacity`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCompositionLayer.opacity`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "opacity"))]
    pub fn opacity(&self) -> f32 {
        match self.absent {}
    }

    /// `XRCompositionLayer.opacity`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCompositionLayer.opacity`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "opacity"))]
    pub fn set_opacity(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `XRCompositionLayer.mipLevels`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCompositionLayer.mipLevels`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "mipLevels"))]
    pub fn mip_levels(&self) -> u32 {
        match self.absent {}
    }

    /// `XRCompositionLayer.needsRedraw`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCompositionLayer.needsRedraw`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "needsRedraw"))]
    pub fn needs_redraw(&self) -> bool {
        match self.absent {}
    }

    /// `XRCompositionLayer.destroy`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRCompositionLayer.destroy`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "destroy"))]
    pub fn destroy(&self) {
        match self.absent {}
    }
}

/// `XRProjectionLayer`: [MDN](https://developer.mozilla.org/docs/Web/API/XRProjectionLayer).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRProjectionLayer`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRProjectionLayer"))]
pub struct XrProjectionLayer {
    pub(in crate::web::sys) parent: XrCompositionLayer,
}

impl std::ops::Deref for XrProjectionLayer {
    type Target = XrCompositionLayer;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &XrCompositionLayer {
        &self.parent
    }
}

impl Clone for XrProjectionLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrProjectionLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrProjectionLayer {}

impl Handle for XrProjectionLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrProjectionLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRProjectionLayer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
