// What `gamepad` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `GamepadHapticsResult`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GamepadHapticsResult {
    #[cfg_attr(rydshift, rydshift::web(value = "complete"))]
    Complete,
    #[cfg_attr(rydshift, rydshift::web(value = "preempted"))]
    Preempted,
}

/// The dictionary `GamepadEffectParameters`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct GamepadEffectParameters {
    #[cfg_attr(rydshift, rydshift::web(member = "duration"))]
    pub duration: Option<u64>,
    #[cfg_attr(rydshift, rydshift::web(member = "startDelay"))]
    pub start_delay: Option<u64>,
    #[cfg_attr(rydshift, rydshift::web(member = "strongMagnitude"))]
    pub strong_magnitude: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "weakMagnitude"))]
    pub weak_magnitude: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "leftTrigger"))]
    pub left_trigger:
        Option<crate::Detected<crate::features::GamepadEffectParametersLeftTrigger, f64>>,
    #[cfg_attr(rydshift, rydshift::web(member = "rightTrigger"))]
    pub right_trigger:
        Option<crate::Detected<crate::features::GamepadEffectParametersRightTrigger, f64>>,
}

/// The dictionary `GamepadEventInit`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct GamepadEventInit {
    #[cfg_attr(rydshift, rydshift::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "gamepad"))]
    pub gamepad: Option<Option<Gamepad>>,
}
