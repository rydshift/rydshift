// What `webxr` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl XrSession {
    /// `XRSession.visibilityState`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.visibilityState`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "visibilityState"))]
    pub fn visibility_state(&self) -> XrVisibilityState {
        match self.absent {}
    }

    /// `XRSession.renderState`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.renderState`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "renderState"))]
    pub fn render_state(&self) -> XrRenderState {
        match self.absent {}
    }

    /// `XRSession.inputSources`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.inputSources`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "inputSources"))]
    pub fn input_sources(&self) -> XrInputSourceArray {
        match self.absent {}
    }

    /// `XRSession.enabledFeatures`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.enabledFeatures`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "enabledFeatures"))]
    pub fn enabled_features(
        &self,
        feature: crate::web::sys::features::XrSessionEnabledFeatures,
    ) -> Vec<String> {
        let _ = feature;
        match self.absent {}
    }

    /// `XRSession.updateRenderState`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.updateRenderState`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "updateRenderState", throws))]
    pub fn update_render_state(&self) -> Result<(), XrSessionUpdateRenderStateError> {
        match self.absent {}
    }

    /// `XRSession.updateRenderState`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.updateRenderState`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "updateRenderState", throws))]
    pub fn update_render_state_with_state(
        &self,
        state: &XrRenderStateInit,
    ) -> Result<(), XrSessionUpdateRenderStateError> {
        let _ = state;
        match self.absent {}
    }

    /// `XRSession.requestReferenceSpace`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.requestReferenceSpace`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "requestReferenceSpace", throws, promise)
    )]
    pub fn request_reference_space(
        &self,
        type_: XrReferenceSpaceType,
    ) -> Promised<Result<XrReferenceSpace, JsError>> {
        let _ = type_;
        match self.absent {}
    }

    /// `XRSession.requestAnimationFrame`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.requestAnimationFrame`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "requestAnimationFrame"))]
    pub fn request_animation_frame(&self, callback: &JsFunction) -> u32 {
        let _ = callback;
        match self.absent {}
    }

    /// `XRSession.cancelAnimationFrame`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.cancelAnimationFrame`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "cancelAnimationFrame"))]
    pub fn cancel_animation_frame(&self, handle: u32) {
        let _ = handle;
        match self.absent {}
    }

    /// `XRSession.end`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.end`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "end", throws, promise))]
    pub fn end(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }
}

impl XrSession {
    /// `XRSession.onend`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.end_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onend"))]
    pub fn onend(&self) -> JsValue {
        match self.absent {}
    }

    /// `XRSession.onend`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.end_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onend"))]
    pub fn set_onend(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `XRSession.oninputsourceschange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.inputsourceschange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oninputsourceschange"))]
    pub fn oninputsourceschange(&self) -> JsValue {
        match self.absent {}
    }

    /// `XRSession.oninputsourceschange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.inputsourceschange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oninputsourceschange"))]
    pub fn set_oninputsourceschange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `XRSession.onselect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.select_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onselect"))]
    pub fn onselect(&self) -> JsValue {
        match self.absent {}
    }

    /// `XRSession.onselect`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.select_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onselect"))]
    pub fn set_onselect(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `XRSession.onselectstart`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.selectstart_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onselectstart"))]
    pub fn onselectstart(&self) -> JsValue {
        match self.absent {}
    }

    /// `XRSession.onselectstart`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.selectstart_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onselectstart"))]
    pub fn set_onselectstart(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `XRSession.onselectend`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.selectend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onselectend"))]
    pub fn onselectend(&self) -> JsValue {
        match self.absent {}
    }

    /// `XRSession.onselectend`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.XRSession.selectend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onselectend"))]
    pub fn set_onselectend(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
