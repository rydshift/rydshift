// What `gamepad` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgsvgElement {
    /// `SVGSVGElement.ongamepadconnected`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepadconnected_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ongamepadconnected"))]
    pub fn ongamepadconnected(
        &self,
        feature: crate::web::sys::features::SvgsvgElementOngamepadconnected,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGSVGElement.ongamepadconnected`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepadconnected_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ongamepadconnected"))]
    pub fn set_ongamepadconnected(
        &self,
        feature: crate::web::sys::features::SvgsvgElementOngamepadconnected,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SVGSVGElement.ongamepaddisconnected`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepaddisconnected_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ongamepaddisconnected"))]
    pub fn ongamepaddisconnected(
        &self,
        feature: crate::web::sys::features::SvgsvgElementOngamepaddisconnected,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGSVGElement.ongamepaddisconnected`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepaddisconnected_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ongamepaddisconnected"))]
    pub fn set_ongamepaddisconnected(
        &self,
        feature: crate::web::sys::features::SvgsvgElementOngamepaddisconnected,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `Gamepad`: [MDN](https://developer.mozilla.org/docs/Web/API/Gamepad).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Gamepad"))]
pub struct Gamepad {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Gamepad {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Gamepad {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Gamepad {}

impl Handle for Gamepad {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Gamepad {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Gamepad"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Gamepad {
    /// `Gamepad.id`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "id"))]
    pub fn id(&self) -> String {
        match self.absent {}
    }

    /// `Gamepad.index`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "index"))]
    pub fn index(&self) -> i32 {
        match self.absent {}
    }

    /// `Gamepad.connected`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "connected"))]
    pub fn connected(&self) -> bool {
        match self.absent {}
    }

    /// `Gamepad.timestamp`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "timestamp"))]
    pub fn timestamp(&self) -> f64 {
        match self.absent {}
    }

    /// `Gamepad.mapping`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "mapping"))]
    pub fn mapping(&self) -> GamepadMappingType {
        match self.absent {}
    }

    /// `Gamepad.axes`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "axes"))]
    pub fn axes(&self) -> Vec<f64> {
        match self.absent {}
    }

    /// `Gamepad.buttons`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "buttons"))]
    pub fn buttons(&self) -> Vec<GamepadButton> {
        match self.absent {}
    }

    /// `Gamepad.vibrationActuator`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Gamepad.vibrationActuator`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "vibrationActuator"))]
    pub fn vibration_actuator(
        &self,
        feature: crate::web::sys::features::GamepadVibrationActuator,
    ) -> GamepadHapticActuator {
        let _ = feature;
        match self.absent {}
    }
}

/// `GamepadButton`: [MDN](https://developer.mozilla.org/docs/Web/API/GamepadButton).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GamepadButton"))]
pub struct GamepadButton {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GamepadButton {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GamepadButton {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GamepadButton {}

impl Handle for GamepadButton {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GamepadButton {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GamepadButton"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
