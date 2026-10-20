// What `webxrlayers` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrWebGlBinding {
    /// `new XRWebGLBinding(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.XRWebGLBinding`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "XRWebGLBinding", throws))]
    pub fn new(
        scope: &Window,
        feature: crate::features::XrWebGlBinding,
        session: &XrSession,
        context: XrWebGlRenderingContext,
    ) -> Result<XrWebGlBinding, XrWebGlBindingConstructorError> {
        let _ = (feature, session, context);
        match scope.absent {}
    }

    /// `XRWebGLBinding.nativeProjectionScaleFactor`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.nativeProjectionScaleFactor`).
    #[cfg_attr(rydshift, rydshift::host(getter = "nativeProjectionScaleFactor"))]
    pub fn native_projection_scale_factor(
        &self,
        feature: crate::features::XrWebGlBindingNativeProjectionScaleFactor,
    ) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `XRWebGLBinding.usesDepthValues`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.usesDepthValues`).
    #[cfg_attr(rydshift, rydshift::host(getter = "usesDepthValues"))]
    pub fn uses_depth_values(
        &self,
        feature: crate::features::XrWebGlBindingUsesDepthValues,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `XRWebGLBinding.createProjectionLayer`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createProjectionLayer`).
    #[cfg_attr(rydshift, rydshift::host(method = "createProjectionLayer", throws))]
    pub fn create_projection_layer(
        &self,
        feature: crate::features::XrWebGlBindingCreateProjectionLayer,
    ) -> Result<XrProjectionLayer, XrWebGlBindingCreateProjectionLayerError> {
        let _ = feature;
        match self.absent {}
    }

    /// `XRWebGLBinding.createProjectionLayer`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createProjectionLayer`).
    #[cfg_attr(rydshift, rydshift::host(method = "createProjectionLayer", throws))]
    pub fn create_projection_layer_with_init(
        &self,
        feature: crate::features::XrWebGlBindingCreateProjectionLayer,
        init: &XrProjectionLayerInit,
    ) -> Result<XrProjectionLayer, XrWebGlBindingCreateProjectionLayerError> {
        let _ = (feature, init);
        match self.absent {}
    }

    /// `XRWebGLBinding.createQuadLayer`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createQuadLayer`).
    #[cfg_attr(rydshift, rydshift::host(method = "createQuadLayer", throws))]
    pub fn create_quad_layer(
        &self,
        feature: crate::features::XrWebGlBindingCreateQuadLayer,
    ) -> Result<XrQuadLayer, XrWebGlBindingCreateQuadLayerError> {
        let _ = feature;
        match self.absent {}
    }

    /// `XRWebGLBinding.createQuadLayer`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createQuadLayer`).
    #[cfg_attr(rydshift, rydshift::host(method = "createQuadLayer", throws))]
    pub fn create_quad_layer_with_init(
        &self,
        feature: crate::features::XrWebGlBindingCreateQuadLayer,
        init: &XrQuadLayerInit,
    ) -> Result<XrQuadLayer, XrWebGlBindingCreateQuadLayerError> {
        let _ = (feature, init);
        match self.absent {}
    }

    /// `XRWebGLBinding.createCylinderLayer`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createCylinderLayer`).
    #[cfg_attr(rydshift, rydshift::host(method = "createCylinderLayer", throws))]
    pub fn create_cylinder_layer(
        &self,
        feature: crate::features::XrWebGlBindingCreateCylinderLayer,
    ) -> Result<XrCylinderLayer, XrWebGlBindingCreateCylinderLayerError> {
        let _ = feature;
        match self.absent {}
    }

    /// `XRWebGLBinding.createCylinderLayer`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createCylinderLayer`).
    #[cfg_attr(rydshift, rydshift::host(method = "createCylinderLayer", throws))]
    pub fn create_cylinder_layer_with_init(
        &self,
        feature: crate::features::XrWebGlBindingCreateCylinderLayer,
        init: &XrCylinderLayerInit,
    ) -> Result<XrCylinderLayer, XrWebGlBindingCreateCylinderLayerError> {
        let _ = (feature, init);
        match self.absent {}
    }

    /// `XRWebGLBinding.createEquirectLayer`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRWebGLBinding.createEquirectLayer`).
    #[cfg_attr(rydshift, rydshift::host(method = "createEquirectLayer", throws))]
    pub fn create_equirect_layer(
        &self,
        feature: crate::features::XrWebGlBindingCreateEquirectLayer,
    ) -> Result<XrEquirectLayer, XrWebGlBindingCreateEquirectLayerError> {
        let _ = feature;
        match self.absent {}
    }
}
