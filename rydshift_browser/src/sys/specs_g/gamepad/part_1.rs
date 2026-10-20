// What `gamepad` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlFrameSetElement {
    /// `HTMLFrameSetElement.ongamepadconnected`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepadconnected_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ongamepadconnected"))]
    pub fn ongamepadconnected(
        &self,
        feature: crate::features::HtmlFrameSetElementOngamepadconnected,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLFrameSetElement.ongamepadconnected`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepadconnected_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "ongamepadconnected"))]
    pub fn set_ongamepadconnected(
        &self,
        feature: crate::features::HtmlFrameSetElementOngamepadconnected,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLFrameSetElement.ongamepaddisconnected`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepaddisconnected_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ongamepaddisconnected"))]
    pub fn ongamepaddisconnected(
        &self,
        feature: crate::features::HtmlFrameSetElementOngamepaddisconnected,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLFrameSetElement.ongamepaddisconnected`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.gamepaddisconnected_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "ongamepaddisconnected"))]
    pub fn set_ongamepaddisconnected(
        &self,
        feature: crate::features::HtmlFrameSetElementOngamepaddisconnected,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `Gamepad`: [MDN](https://developer.mozilla.org/docs/Web/API/Gamepad).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "Gamepad"))]
pub struct Gamepad {
    pub(in crate::sys) absent: Absent,
}

impl Clone for Gamepad {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Gamepad {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Gamepad {}

impl Handle for Gamepad {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Gamepad {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Gamepad"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Gamepad {
    /// `Gamepad.id`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "id"))]
    pub fn id(&self) -> String {
        match self.absent {}
    }

    /// `Gamepad.index`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "index"))]
    pub fn index(&self) -> i32 {
        match self.absent {}
    }

    /// `Gamepad.connected`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "connected"))]
    pub fn connected(&self) -> bool {
        match self.absent {}
    }

    /// `Gamepad.timestamp`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "timestamp"))]
    pub fn timestamp(&self) -> f64 {
        match self.absent {}
    }

    /// `Gamepad.mapping`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "mapping"))]
    pub fn mapping(&self) -> GamepadMappingType {
        match self.absent {}
    }

    /// `Gamepad.axes`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "axes"))]
    pub fn axes(&self) -> Vec<f64> {
        match self.absent {}
    }

    /// `Gamepad.buttons`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "buttons"))]
    pub fn buttons(&self) -> Vec<GamepadButton> {
        match self.absent {}
    }

    /// `Gamepad.vibrationActuator`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Gamepad.vibrationActuator`).
    #[cfg_attr(rydshift, rydshift::host(getter = "vibrationActuator"))]
    pub fn vibration_actuator(
        &self,
        feature: crate::features::GamepadVibrationActuator,
    ) -> GamepadHapticActuator {
        let _ = feature;
        match self.absent {}
    }
}

/// `GamepadButton`: [MDN](https://developer.mozilla.org/docs/Web/API/GamepadButton).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "GamepadButton"))]
pub struct GamepadButton {
    pub(in crate::sys) absent: Absent,
}

impl Clone for GamepadButton {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GamepadButton {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GamepadButton {}

impl Handle for GamepadButton {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GamepadButton {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "GamepadButton"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
