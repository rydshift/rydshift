// What `webxr` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `XRWebGLLayer`: [MDN](https://developer.mozilla.org/docs/Web/API/XRWebGLLayer).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLLayer`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRWebGLLayer"))]
pub struct XrWebGlLayer {
    pub(in crate::web::sys) parent: XrLayer,
}

impl std::ops::Deref for XrWebGlLayer {
    type Target = XrLayer;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &XrLayer {
        &self.parent
    }
}

impl Clone for XrWebGlLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrWebGlLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrWebGlLayer {}

impl Handle for XrWebGlLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrWebGlLayer {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRWebGLLayer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl XrWebGlLayer {
    /// `new XRWebGLLayer(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLLayer.XRWebGLLayer`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "XRWebGLLayer", throws))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::XrWebGlLayer,
        session: &XrSession,
        context: XrWebGlRenderingContext,
    ) -> Result<XrWebGlLayer, XrWebGlLayerConstructorError> {
        let _ = (feature, session, context);
        match scope.absent {}
    }

    /// `new XRWebGLLayer(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLLayer.XRWebGLLayer`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "XRWebGLLayer", throws))]
    pub fn new_with_layer_init(
        scope: &Window,
        feature: crate::web::sys::features::XrWebGlLayer,
        session: &XrSession,
        context: XrWebGlRenderingContext,
        layer_init: &XrWebGlLayerInit,
    ) -> Result<XrWebGlLayer, XrWebGlLayerConstructorError> {
        let _ = (feature, session, context, layer_init);
        match scope.absent {}
    }

    /// `XRWebGLLayer.antialias`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLLayer.antialias`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "antialias"))]
    pub fn antialias(&self) -> bool {
        match self.absent {}
    }

    /// `XRWebGLLayer.ignoreDepthValues`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLLayer.ignoreDepthValues`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ignoreDepthValues"))]
    pub fn ignore_depth_values(&self) -> bool {
        match self.absent {}
    }

    /// `XRWebGLLayer.framebuffer`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLLayer.framebuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "framebuffer"))]
    pub fn framebuffer(&self) -> Option<WebGlFramebuffer> {
        match self.absent {}
    }

    /// `XRWebGLLayer.framebufferWidth`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLLayer.framebufferWidth`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "framebufferWidth"))]
    pub fn framebuffer_width(&self) -> u32 {
        match self.absent {}
    }

    /// `XRWebGLLayer.framebufferHeight`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLLayer.framebufferHeight`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "framebufferHeight"))]
    pub fn framebuffer_height(&self) -> u32 {
        match self.absent {}
    }

    /// `XRWebGLLayer.getViewport`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLLayer.getViewport`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getViewport", throws))]
    pub fn get_viewport(
        &self,
        view: &XrView,
    ) -> Result<Option<XrViewport>, XrWebGlLayerGetViewportError> {
        let _ = view;
        match self.absent {}
    }

    /// `XRWebGLLayer.getNativeFramebufferScaleFactor`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLLayer.getNativeFramebufferScaleFactor_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "XRWebGLLayer.getNativeFramebufferScaleFactor")
    )]
    pub fn get_native_framebuffer_scale_factor(
        scope: &Window,
        feature: crate::web::sys::features::XrWebGlLayer,
        session: &XrSession,
    ) -> f64 {
        let _ = (feature, session);
        match scope.absent {}
    }
}

/// `XRSessionEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/XRSessionEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRSessionEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XRSessionEvent"))]
pub struct XrSessionEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for XrSessionEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for XrSessionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XrSessionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XrSessionEvent {}

impl Handle for XrSessionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XrSessionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XRSessionEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
