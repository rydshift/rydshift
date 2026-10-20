// What `gamepad` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `GamepadMappingType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GamepadMappingType {
    #[cfg_attr(rydshift, rydshift::host(value = ""))]
    Empty,
    #[cfg_attr(rydshift, rydshift::host(value = "standard"))]
    Standard,
    #[cfg_attr(rydshift, rydshift::host(value = "xr-standard"))]
    XrStandard,
}

/// The enumeration `GamepadHapticEffectType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GamepadHapticEffectType {
    #[cfg_attr(rydshift, rydshift::host(value = "dual-rumble"))]
    DualRumble,
    #[cfg_attr(rydshift, rydshift::host(value = "trigger-rumble"))]
    TriggerRumble,
}

/// The enumeration `GamepadHapticsResult`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GamepadHapticsResult {
    #[cfg_attr(rydshift, rydshift::host(value = "complete"))]
    Complete,
    #[cfg_attr(rydshift, rydshift::host(value = "preempted"))]
    Preempted,
}

/// The dictionary `GamepadEffectParameters`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct GamepadEffectParameters {
    #[cfg_attr(rydshift, rydshift::host(member = "duration"))]
    pub duration: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "startDelay"))]
    pub start_delay: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "strongMagnitude"))]
    pub strong_magnitude: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "weakMagnitude"))]
    pub weak_magnitude: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "leftTrigger"))]
    pub left_trigger:
        Option<crate::Detected<crate::features::GamepadEffectParametersLeftTrigger, f64>>,
    #[cfg_attr(rydshift, rydshift::host(member = "rightTrigger"))]
    pub right_trigger:
        Option<crate::Detected<crate::features::GamepadEffectParametersRightTrigger, f64>>,
}

/// The dictionary `GamepadEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct GamepadEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "gamepad"))]
    pub gamepad: Option<Option<Gamepad>>,
}
