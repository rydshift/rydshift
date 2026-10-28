// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `FileSystemFileHandle.createWritable`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.FileSystemFileHandle.createWritable`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FileSystemFileHandleCreateWritable {
    _detected: (),
}

impl FileSystemFileHandleCreateWritable {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "FileSystemFileHandle.createWritable")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FileSystemWritableFileStream`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.FileSystemWritableFileStream`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FileSystemWritableFileStream {
    _detected: (),
}

impl FileSystemWritableFileStream {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "FileSystemWritableFileStream")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Gamepad.vibrationActuator`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Gamepad.vibrationActuator`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadVibrationActuator {
    _detected: (),
}

impl GamepadVibrationActuator {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Gamepad.vibrationActuator")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Gamepad.hand`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.Gamepad.hand`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadHand {
    _detected: (),
}

impl GamepadHand {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Gamepad.hand"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Gamepad.hapticActuators`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.Gamepad.hapticActuators`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadHapticActuators {
    _detected: (),
}

impl GamepadHapticActuators {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Gamepad.hapticActuators")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GamepadPose`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.GamepadPose`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadPose {
    _detected: (),
}

impl GamepadPose {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GamepadPose"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GamepadButton.touched`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.GamepadButton.touched`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadButtonTouched {
    _detected: (),
}

impl GamepadButtonTouched {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "GamepadButton.touched"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GamepadHapticActuator`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.GamepadHapticActuator`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadHapticActuator {
    _detected: (),
}

impl GamepadHapticActuator {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "GamepadHapticActuator"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GamepadHapticActuator.effects`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GamepadHapticActuator.effects`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadHapticActuatorEffects {
    _detected: (),
}

impl GamepadHapticActuatorEffects {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "GamepadHapticActuator.effects")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GamepadHapticActuator.playEffect`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GamepadHapticActuator.playEffect`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadHapticActuatorPlayEffect {
    _detected: (),
}

impl GamepadHapticActuatorPlayEffect {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "GamepadHapticActuator.playEffect")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `GamepadHapticActuator.reset`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GamepadHapticActuator.reset`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadHapticActuatorReset {
    _detected: (),
}

impl GamepadHapticActuatorReset {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "GamepadHapticActuator.reset")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
