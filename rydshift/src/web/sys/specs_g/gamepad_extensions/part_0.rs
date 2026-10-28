// What `gamepad-extensions` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Gamepad {
    /// `Gamepad.hand`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.Gamepad.hand`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hand"))]
    pub fn hand(&self, feature: crate::web::sys::features::GamepadHand) -> GamepadHand {
        let _ = feature;
        match self.absent {}
    }

    /// `Gamepad.hapticActuators`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.Gamepad.hapticActuators`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hapticActuators"))]
    pub fn haptic_actuators(
        &self,
        feature: crate::web::sys::features::GamepadHapticActuators,
    ) -> Vec<GamepadHapticActuator> {
        let _ = feature;
        match self.absent {}
    }

    /// `Gamepad.pose`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.Gamepad.pose`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pose"))]
    pub fn pose(&self, feature: crate::web::sys::features::GamepadPose) -> Option<GamepadPose> {
        let _ = feature;
        match self.absent {}
    }
}

impl GamepadHapticActuator {
    /// `GamepadHapticActuator.pulse`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.GamepadHapticActuator.pulse`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "pulse", throws, promise))]
    pub fn pulse(
        &self,
        feature: crate::web::sys::features::GamepadHapticActuatorPulse,
        value: f64,
        duration: f64,
    ) -> Promised<Result<bool, JsError>> {
        let _ = (feature, value, duration);
        match self.absent {}
    }
}

/// `GamepadPose`: [MDN](https://developer.mozilla.org/docs/Web/API/GamepadPose).
/// Shipped by Gecko, not by every engine (browser-compat-data `api.GamepadPose`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GamepadPose"))]
pub struct GamepadPose {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GamepadPose {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GamepadPose {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GamepadPose {}

impl Handle for GamepadPose {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GamepadPose {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GamepadPose"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GamepadPose {
    /// `GamepadPose.hasOrientation`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.GamepadPose.hasOrientation`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hasOrientation"))]
    pub fn has_orientation(&self) -> bool {
        match self.absent {}
    }

    /// `GamepadPose.hasPosition`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.GamepadPose.hasPosition`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hasPosition"))]
    pub fn has_position(&self) -> bool {
        match self.absent {}
    }

    /// `GamepadPose.position`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.GamepadPose.position`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "position", throws))]
    pub fn position(&self) -> Result<JsValue, JsError> {
        match self.absent {}
    }

    /// `GamepadPose.linearVelocity`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.GamepadPose.linearVelocity`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "linearVelocity", throws))]
    pub fn linear_velocity(&self) -> Result<JsValue, JsError> {
        match self.absent {}
    }

    /// `GamepadPose.linearAcceleration`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.GamepadPose.linearAcceleration`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "linearAcceleration", throws))]
    pub fn linear_acceleration(&self) -> Result<JsValue, JsError> {
        match self.absent {}
    }

    /// `GamepadPose.orientation`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.GamepadPose.orientation`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "orientation", throws))]
    pub fn orientation(&self) -> Result<JsValue, JsError> {
        match self.absent {}
    }

    /// `GamepadPose.angularVelocity`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.GamepadPose.angularVelocity`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "angularVelocity", throws))]
    pub fn angular_velocity(&self) -> Result<JsValue, JsError> {
        match self.absent {}
    }

    /// `GamepadPose.angularAcceleration`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.GamepadPose.angularAcceleration`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "angularAcceleration", throws))]
    pub fn angular_acceleration(&self) -> Result<JsValue, JsError> {
        match self.absent {}
    }
}

/// The enumeration `GamepadHand`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GamepadHand {
    #[cfg_attr(rydshift, rydshift_tool::web(value = ""))]
    Empty,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "left"))]
    Left,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "right"))]
    Right,
}
