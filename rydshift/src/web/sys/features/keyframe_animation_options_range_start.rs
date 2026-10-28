// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope takes `KeyframeAnimationOptions.rangeStart`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Element.animate.options_rangeStart_parameter`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct KeyframeAnimationOptionsRangeStart {
    _detected: (),
}

impl KeyframeAnimationOptionsRangeStart {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_arguments = r#"[{"call":{"Method":{"member":"animate"}},"leading":["Null"],"route":[{"member":"rangeStart","before":[["delay","Undefined"],["direction","Undefined"],["duration","Undefined"],["easing","Undefined"],["endDelay","Undefined"],["fill","Undefined"],["iterationStart","Undefined"],["iterations","Undefined"],["playbackRate","Undefined"],["composite","Undefined"],["iterationComposite","Undefined"],["pseudoElement","Undefined"],["id","Undefined"],["rangeEnd","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::web::sys::Element) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `KeyframeAnimationOptions.timeline`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Element.animate.options_timeline_parameter`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct KeyframeAnimationOptionsTimeline {
    _detected: (),
}

impl KeyframeAnimationOptionsTimeline {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_arguments = r#"[{"call":{"Method":{"member":"animate"}},"leading":["Null"],"route":[{"member":"timeline","before":[["delay","Undefined"],["direction","Undefined"],["duration","Undefined"],["easing","Undefined"],["endDelay","Undefined"],["fill","Undefined"],["iterationStart","Undefined"],["iterations","Undefined"],["playbackRate","Undefined"],["composite","Undefined"],["iterationComposite","Undefined"],["pseudoElement","Undefined"],["id","Undefined"],["rangeEnd","Undefined"],["rangeStart","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::web::sys::Element) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `GamepadEffectParameters.leftTrigger`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GamepadHapticActuator.playEffect.params_leftTrigger_parameter`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadEffectParametersLeftTrigger {
    _detected: (),
}

impl GamepadEffectParametersLeftTrigger {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_arguments = r#"[{"call":{"Method":{"member":"playEffect"}},"leading":[{"Text":"dual-rumble"}],"route":[{"member":"leftTrigger","before":[["duration","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::web::sys::GamepadHapticActuator) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `GamepadEffectParameters.rightTrigger`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GamepadHapticActuator.playEffect.params_rightTrigger_parameter`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadEffectParametersRightTrigger {
    _detected: (),
}

impl GamepadEffectParametersRightTrigger {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_arguments = r#"[{"call":{"Method":{"member":"playEffect"}},"leading":[{"Text":"dual-rumble"}],"route":[{"member":"rightTrigger","before":[["duration","Undefined"],["leftTrigger","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::web::sys::GamepadHapticActuator) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `ShareData.files`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Navigator.share.data_files_parameter`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ShareDataFiles {
    _detected: (),
}

impl ShareDataFiles {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_arguments = r#"[{"call":{"Method":{"member":"share"}},"leading":[],"route":[{"member":"files","before":[]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::web::sys::Navigator) -> Option<Self> {
        match target.absent {}
    }
}
