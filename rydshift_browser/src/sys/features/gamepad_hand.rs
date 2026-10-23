// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `Gamepad.hand`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.Gamepad.hand`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadHand {
    _detected: (),
}

impl GamepadHand {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Gamepad.hand"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Gamepad.hapticActuators`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.Gamepad.hapticActuators`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadHapticActuators {
    _detected: (),
}

impl GamepadHapticActuators {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Gamepad.hapticActuators"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GamepadPose`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.GamepadPose`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadPose {
    _detected: (),
}

impl GamepadPose {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GamepadPose"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GamepadButton.touched`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.GamepadButton.touched`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadButtonTouched {
    _detected: (),
}

impl GamepadButtonTouched {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "GamepadButton.touched"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GamepadHapticActuator`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.GamepadHapticActuator`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadHapticActuator {
    _detected: (),
}

impl GamepadHapticActuator {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "GamepadHapticActuator"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GamepadHapticActuator.effects`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GamepadHapticActuator.effects`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadHapticActuatorEffects {
    _detected: (),
}

impl GamepadHapticActuatorEffects {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GamepadHapticActuator.effects")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GamepadHapticActuator.playEffect`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GamepadHapticActuator.playEffect`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadHapticActuatorPlayEffect {
    _detected: (),
}

impl GamepadHapticActuatorPlayEffect {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GamepadHapticActuator.playEffect")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GamepadHapticActuator.reset`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GamepadHapticActuator.reset`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadHapticActuatorReset {
    _detected: (),
}

impl GamepadHapticActuatorReset {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GamepadHapticActuator.reset")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GamepadHapticActuator.pulse`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.GamepadHapticActuator.pulse`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadHapticActuatorPulse {
    _detected: (),
}

impl GamepadHapticActuatorPulse {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "GamepadHapticActuator.pulse")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Sensor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Sensor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Sensor {
    _detected: (),
}

impl Sensor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Sensor"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SensorErrorEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.SensorErrorEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SensorErrorEvent {
    _detected: (),
}

impl SensorErrorEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "SensorErrorEvent"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
