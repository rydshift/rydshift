// What `pointerevents` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Window {
    /// `Window.onpointerover`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onpointerover"))]
    pub fn onpointerover(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.onpointerover`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onpointerover"))]
    pub fn set_onpointerover(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onpointerenter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onpointerenter"))]
    pub fn onpointerenter(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.onpointerenter`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onpointerenter"))]
    pub fn set_onpointerenter(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onpointerdown`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onpointerdown"))]
    pub fn onpointerdown(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.onpointerdown`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onpointerdown"))]
    pub fn set_onpointerdown(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onpointermove`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onpointermove"))]
    pub fn onpointermove(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.onpointermove`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onpointermove"))]
    pub fn set_onpointermove(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onpointerrawupdate`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Element.pointerrawupdate_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onpointerrawupdate"))]
    pub fn onpointerrawupdate(
        &self,
        feature: crate::features::WindowOnpointerrawupdate,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.onpointerrawupdate`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Element.pointerrawupdate_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onpointerrawupdate"))]
    pub fn set_onpointerrawupdate(
        &self,
        feature: crate::features::WindowOnpointerrawupdate,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl Window {
    /// `Window.onpointerup`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onpointerup"))]
    pub fn onpointerup(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.onpointerup`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onpointerup"))]
    pub fn set_onpointerup(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onpointercancel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onpointercancel"))]
    pub fn onpointercancel(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.onpointercancel`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onpointercancel"))]
    pub fn set_onpointercancel(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onpointerout`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onpointerout"))]
    pub fn onpointerout(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.onpointerout`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onpointerout"))]
    pub fn set_onpointerout(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onpointerleave`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onpointerleave"))]
    pub fn onpointerleave(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.onpointerleave`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onpointerleave"))]
    pub fn set_onpointerleave(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.ongotpointercapture`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ongotpointercapture"))]
    pub fn ongotpointercapture(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.ongotpointercapture`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ongotpointercapture"))]
    pub fn set_ongotpointercapture(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl Window {
    /// `Window.onlostpointercapture`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onlostpointercapture"))]
    pub fn onlostpointercapture(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.onlostpointercapture`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onlostpointercapture"))]
    pub fn set_onlostpointercapture(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl Navigator {
    /// `Navigator.maxTouchPoints`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "maxTouchPoints"))]
    pub fn max_touch_points(&self) -> i32 {
        match self.absent {}
    }
}
