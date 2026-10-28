// What `webxrlayers` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrWebGlBinding {
    /// `new XRWebGLBinding(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.XRWebGLBinding`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "XRWebGLBinding", throws))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::XrWebGlBinding,
        session: &XrSession,
        context: XrWebGlRenderingContext,
    ) -> Result<XrWebGlBinding, XrWebGlBindingConstructorError> {
        let _ = (feature, session, context);
        match scope.absent {}
    }

    /// `XRWebGLBinding.nativeProjectionScaleFactor`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.nativeProjectionScaleFactor`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "nativeProjectionScaleFactor"))]
    pub fn native_projection_scale_factor(
        &self,
        feature: crate::web::sys::features::XrWebGlBindingNativeProjectionScaleFactor,
    ) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `XRWebGLBinding.usesDepthValues`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.usesDepthValues`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "usesDepthValues"))]
    pub fn uses_depth_values(
        &self,
        feature: crate::web::sys::features::XrWebGlBindingUsesDepthValues,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `XRWebGLBinding.createProjectionLayer`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createProjectionLayer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createProjectionLayer", throws))]
    pub fn create_projection_layer(
        &self,
        feature: crate::web::sys::features::XrWebGlBindingCreateProjectionLayer,
    ) -> Result<XrProjectionLayer, XrWebGlBindingCreateProjectionLayerError> {
        let _ = feature;
        match self.absent {}
    }

    /// `XRWebGLBinding.createProjectionLayer`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createProjectionLayer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createProjectionLayer", throws))]
    pub fn create_projection_layer_with_init(
        &self,
        feature: crate::web::sys::features::XrWebGlBindingCreateProjectionLayer,
        init: &XrProjectionLayerInit,
    ) -> Result<XrProjectionLayer, XrWebGlBindingCreateProjectionLayerError> {
        let _ = (feature, init);
        match self.absent {}
    }

    /// `XRWebGLBinding.createQuadLayer`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createQuadLayer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createQuadLayer", throws))]
    pub fn create_quad_layer(
        &self,
        feature: crate::web::sys::features::XrWebGlBindingCreateQuadLayer,
    ) -> Result<XrQuadLayer, XrWebGlBindingCreateQuadLayerError> {
        let _ = feature;
        match self.absent {}
    }

    /// `XRWebGLBinding.createQuadLayer`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createQuadLayer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createQuadLayer", throws))]
    pub fn create_quad_layer_with_init(
        &self,
        feature: crate::web::sys::features::XrWebGlBindingCreateQuadLayer,
        init: &XrQuadLayerInit,
    ) -> Result<XrQuadLayer, XrWebGlBindingCreateQuadLayerError> {
        let _ = (feature, init);
        match self.absent {}
    }

    /// `XRWebGLBinding.createCylinderLayer`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createCylinderLayer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createCylinderLayer", throws))]
    pub fn create_cylinder_layer(
        &self,
        feature: crate::web::sys::features::XrWebGlBindingCreateCylinderLayer,
    ) -> Result<XrCylinderLayer, XrWebGlBindingCreateCylinderLayerError> {
        let _ = feature;
        match self.absent {}
    }

    /// `XRWebGLBinding.createCylinderLayer`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createCylinderLayer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createCylinderLayer", throws))]
    pub fn create_cylinder_layer_with_init(
        &self,
        feature: crate::web::sys::features::XrWebGlBindingCreateCylinderLayer,
        init: &XrCylinderLayerInit,
    ) -> Result<XrCylinderLayer, XrWebGlBindingCreateCylinderLayerError> {
        let _ = (feature, init);
        match self.absent {}
    }

    /// `XRWebGLBinding.createEquirectLayer`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createEquirectLayer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createEquirectLayer", throws))]
    pub fn create_equirect_layer(
        &self,
        feature: crate::web::sys::features::XrWebGlBindingCreateEquirectLayer,
    ) -> Result<XrEquirectLayer, XrWebGlBindingCreateEquirectLayerError> {
        let _ = feature;
        match self.absent {}
    }
}
