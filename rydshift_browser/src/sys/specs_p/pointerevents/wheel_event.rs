// What `pointerevents` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WheelEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/WheelEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::web(interface = "WheelEvent"))]
pub struct WheelEvent {
    pub(in crate::sys) parent: MouseEvent,
}

impl std::ops::Deref for WheelEvent {
    type Target = MouseEvent;

    #[cfg_attr(rydshift, rydshift::web(upcast))]
    fn deref(&self) -> &MouseEvent {
        &self.parent
    }
}

impl Clone for WheelEvent {
    #[cfg_attr(rydshift, rydshift::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WheelEvent {
    #[cfg_attr(rydshift, rydshift::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WheelEvent {}

impl Handle for WheelEvent {
    #[cfg_attr(rydshift, rydshift::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WheelEvent {
    #[cfg_attr(rydshift, rydshift::web(instance_of = "WheelEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl WheelEvent {
    /// `new WheelEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(constructor = "WheelEvent", throws))]
    pub fn new(scope: &Window, type_: &str) -> Result<WheelEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new WheelEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(constructor = "WheelEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &WheelEventInit,
    ) -> Result<WheelEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `WheelEvent.deltaX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "deltaX"))]
    pub fn delta_x(&self) -> f64 {
        match self.absent {}
    }

    /// `WheelEvent.deltaY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "deltaY"))]
    pub fn delta_y(&self) -> f64 {
        match self.absent {}
    }

    /// `WheelEvent.deltaZ`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "deltaZ"))]
    pub fn delta_z(&self) -> f64 {
        match self.absent {}
    }

    /// `WheelEvent.deltaMode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::web(getter = "deltaMode"))]
    pub fn delta_mode(&self) -> u32 {
        match self.absent {}
    }

    /// `WheelEvent.momentum`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WheelEvent.momentum`).
    #[cfg_attr(rydshift, rydshift::web(getter = "momentum"))]
    pub fn momentum(&self, feature: crate::features::WheelEventMomentum) -> bool {
        let _ = feature;
        match self.absent {}
    }
}

impl WheelEvent {
    /// `WheelEvent.DOM_DELTA_PIXEL`.
    pub const DOM_DELTA_PIXEL: u32 = 0x00;

    /// `WheelEvent.DOM_DELTA_LINE`.
    pub const DOM_DELTA_LINE: u32 = 0x01;

    /// `WheelEvent.DOM_DELTA_PAGE`.
    pub const DOM_DELTA_PAGE: u32 = 0x02;
}

/// The dictionary `PointerEventInit`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct PointerEventInit {
    #[cfg_attr(rydshift, rydshift::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "view"))]
    pub view: Option<Option<Window>>,
    #[cfg_attr(rydshift, rydshift::web(member = "detail"))]
    pub detail: Option<i32>,
    #[cfg_attr(rydshift, rydshift::web(member = "sourceCapabilities"))]
    pub source_capabilities: Option<Option<InputDeviceCapabilities>>,
    #[cfg_attr(rydshift, rydshift::web(member = "which"))]
    pub which: Option<u32>,
    #[cfg_attr(rydshift, rydshift::web(member = "ctrlKey"))]
    pub ctrl_key: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "shiftKey"))]
    pub shift_key: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "altKey"))]
    pub alt_key: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "metaKey"))]
    pub meta_key: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "modifierAltGraph"))]
    pub modifier_alt_graph: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "modifierCapsLock"))]
    pub modifier_caps_lock: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "modifierFn"))]
    pub modifier_fn: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "modifierFnLock"))]
    pub modifier_fn_lock: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "modifierHyper"))]
    pub modifier_hyper: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "modifierNumLock"))]
    pub modifier_num_lock: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "modifierScrollLock"))]
    pub modifier_scroll_lock: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "modifierSuper"))]
    pub modifier_super: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "modifierSymbol"))]
    pub modifier_symbol: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "modifierSymbolLock"))]
    pub modifier_symbol_lock: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "screenX"))]
    pub screen_x: Option<i32>,
    #[cfg_attr(rydshift, rydshift::web(member = "screenY"))]
    pub screen_y: Option<i32>,
    #[cfg_attr(rydshift, rydshift::web(member = "clientX"))]
    pub client_x: Option<i32>,
    #[cfg_attr(rydshift, rydshift::web(member = "clientY"))]
    pub client_y: Option<i32>,
    #[cfg_attr(rydshift, rydshift::web(member = "button"))]
    pub button: Option<i16>,
    #[cfg_attr(rydshift, rydshift::web(member = "buttons"))]
    pub buttons: Option<u16>,
    #[cfg_attr(rydshift, rydshift::web(member = "relatedTarget"))]
    pub related_target: Option<Option<EventTarget>>,
    #[cfg_attr(rydshift, rydshift::web(member = "movementX"))]
    pub movement_x: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "movementY"))]
    pub movement_y: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "pointerId"))]
    pub pointer_id: Option<i32>,
    #[cfg_attr(rydshift, rydshift::web(member = "width"))]
    pub width: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "height"))]
    pub height: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "pressure"))]
    pub pressure: Option<f32>,
    #[cfg_attr(rydshift, rydshift::web(member = "tangentialPressure"))]
    pub tangential_pressure: Option<f32>,
    #[cfg_attr(rydshift, rydshift::web(member = "tiltX"))]
    pub tilt_x: Option<i32>,
    #[cfg_attr(rydshift, rydshift::web(member = "tiltY"))]
    pub tilt_y: Option<i32>,
    #[cfg_attr(rydshift, rydshift::web(member = "twist"))]
    pub twist: Option<i32>,
    #[cfg_attr(rydshift, rydshift::web(member = "altitudeAngle"))]
    pub altitude_angle: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "azimuthAngle"))]
    pub azimuth_angle: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "pointerType"))]
    pub pointer_type: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "isPrimary"))]
    pub is_primary: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "persistentDeviceId"))]
    pub persistent_device_id: Option<i32>,
    #[cfg_attr(rydshift, rydshift::web(member = "coalescedEvents"))]
    pub coalesced_events: Option<Vec<PointerEvent>>,
    #[cfg_attr(rydshift, rydshift::web(member = "predictedEvents"))]
    pub predicted_events: Option<Vec<PointerEvent>>,
}
