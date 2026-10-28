// What `pointerevents` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.onpointerover`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpointerover"))]
    pub fn onpointerover(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onpointerover`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpointerover"))]
    pub fn set_onpointerover(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onpointerenter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpointerenter"))]
    pub fn onpointerenter(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onpointerenter`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpointerenter"))]
    pub fn set_onpointerenter(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onpointerdown`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpointerdown"))]
    pub fn onpointerdown(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onpointerdown`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpointerdown"))]
    pub fn set_onpointerdown(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onpointermove`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpointermove"))]
    pub fn onpointermove(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onpointermove`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpointermove"))]
    pub fn set_onpointermove(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onpointerrawupdate`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Element.pointerrawupdate_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpointerrawupdate"))]
    pub fn onpointerrawupdate(
        &self,
        feature: crate::web::sys::features::DocumentOnpointerrawupdate,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.onpointerrawupdate`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Element.pointerrawupdate_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpointerrawupdate"))]
    pub fn set_onpointerrawupdate(
        &self,
        feature: crate::web::sys::features::DocumentOnpointerrawupdate,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl Document {
    /// `Document.onpointerup`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpointerup"))]
    pub fn onpointerup(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onpointerup`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpointerup"))]
    pub fn set_onpointerup(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onpointercancel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpointercancel"))]
    pub fn onpointercancel(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onpointercancel`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpointercancel"))]
    pub fn set_onpointercancel(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onpointerout`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpointerout"))]
    pub fn onpointerout(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onpointerout`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpointerout"))]
    pub fn set_onpointerout(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onpointerleave`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpointerleave"))]
    pub fn onpointerleave(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onpointerleave`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpointerleave"))]
    pub fn set_onpointerleave(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.ongotpointercapture`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ongotpointercapture"))]
    pub fn ongotpointercapture(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.ongotpointercapture`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ongotpointercapture"))]
    pub fn set_ongotpointercapture(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl Document {
    /// `Document.onlostpointercapture`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onlostpointercapture"))]
    pub fn onlostpointercapture(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onlostpointercapture`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onlostpointercapture"))]
    pub fn set_onlostpointercapture(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl Element {
    /// `Element.setPointerCapture`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setPointerCapture", throws))]
    pub fn set_pointer_capture(&self, pointer_id: i32) -> Result<(), JsError> {
        let _ = pointer_id;
        match self.absent {}
    }

    /// `Element.releasePointerCapture`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "releasePointerCapture", throws))]
    pub fn release_pointer_capture(&self, pointer_id: i32) -> Result<(), JsError> {
        let _ = pointer_id;
        match self.absent {}
    }

    /// `Element.hasPointerCapture`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "hasPointerCapture"))]
    pub fn has_pointer_capture(&self, pointer_id: i32) -> bool {
        let _ = pointer_id;
        match self.absent {}
    }
}
