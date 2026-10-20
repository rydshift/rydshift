// What `pointerevents` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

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

/// The dictionary `PointerEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct PointerEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "view"))]
    pub view: Option<Option<Window>>,
    #[cfg_attr(rydshift, rydshift::host(member = "detail"))]
    pub detail: Option<i32>,
    #[cfg_attr(rydshift, rydshift::host(member = "which"))]
    pub which: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "sourceCapabilities"))]
    pub source_capabilities: Option<Option<InputDeviceCapabilities>>,
    #[cfg_attr(rydshift, rydshift::host(member = "ctrlKey"))]
    pub ctrl_key: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "shiftKey"))]
    pub shift_key: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "altKey"))]
    pub alt_key: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "metaKey"))]
    pub meta_key: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "modifierAltGraph"))]
    pub modifier_alt_graph: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "modifierCapsLock"))]
    pub modifier_caps_lock: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "modifierFn"))]
    pub modifier_fn: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "modifierFnLock"))]
    pub modifier_fn_lock: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "modifierHyper"))]
    pub modifier_hyper: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "modifierNumLock"))]
    pub modifier_num_lock: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "modifierScrollLock"))]
    pub modifier_scroll_lock: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "modifierSuper"))]
    pub modifier_super: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "modifierSymbol"))]
    pub modifier_symbol: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "modifierSymbolLock"))]
    pub modifier_symbol_lock: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "screenX"))]
    pub screen_x: Option<i32>,
    #[cfg_attr(rydshift, rydshift::host(member = "screenY"))]
    pub screen_y: Option<i32>,
    #[cfg_attr(rydshift, rydshift::host(member = "clientX"))]
    pub client_x: Option<i32>,
    #[cfg_attr(rydshift, rydshift::host(member = "clientY"))]
    pub client_y: Option<i32>,
    #[cfg_attr(rydshift, rydshift::host(member = "button"))]
    pub button: Option<i16>,
    #[cfg_attr(rydshift, rydshift::host(member = "buttons"))]
    pub buttons: Option<u16>,
    #[cfg_attr(rydshift, rydshift::host(member = "relatedTarget"))]
    pub related_target: Option<Option<EventTarget>>,
    #[cfg_attr(rydshift, rydshift::host(member = "movementX"))]
    pub movement_x: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "movementY"))]
    pub movement_y: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "pointerId"))]
    pub pointer_id: Option<i32>,
    #[cfg_attr(rydshift, rydshift::host(member = "width"))]
    pub width: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "height"))]
    pub height: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "pressure"))]
    pub pressure: Option<f32>,
    #[cfg_attr(rydshift, rydshift::host(member = "tangentialPressure"))]
    pub tangential_pressure: Option<f32>,
    #[cfg_attr(rydshift, rydshift::host(member = "tiltX"))]
    pub tilt_x: Option<i32>,
    #[cfg_attr(rydshift, rydshift::host(member = "tiltY"))]
    pub tilt_y: Option<i32>,
    #[cfg_attr(rydshift, rydshift::host(member = "twist"))]
    pub twist: Option<i32>,
    #[cfg_attr(rydshift, rydshift::host(member = "altitudeAngle"))]
    pub altitude_angle: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "azimuthAngle"))]
    pub azimuth_angle: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "pointerType"))]
    pub pointer_type: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "isPrimary"))]
    pub is_primary: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "persistentDeviceId"))]
    pub persistent_device_id: Option<i32>,
    #[cfg_attr(rydshift, rydshift::host(member = "coalescedEvents"))]
    pub coalesced_events: Option<Vec<PointerEvent>>,
    #[cfg_attr(rydshift, rydshift::host(member = "predictedEvents"))]
    pub predicted_events: Option<Vec<PointerEvent>>,
}
