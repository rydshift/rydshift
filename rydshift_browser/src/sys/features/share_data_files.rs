// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope takes `ShareData.files`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Navigator.share.data_files_parameter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ShareDataFiles {
    _detected: (),
}

impl ShareDataFiles {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Method":{"member":"share"}},"leading":[],"route":[{"member":"files","before":[]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::sys::Navigator) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `ShareData.text`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigator.share.data_text_parameter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ShareDataText {
    _detected: (),
}

impl ShareDataText {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Method":{"member":"share"}},"leading":[],"route":[{"member":"text","before":[["files","Undefined"]]}],"value":null,"trailing":0},{"call":{"Method":{"member":"canShare"}},"leading":[],"route":[{"member":"text","before":[["files","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::sys::Navigator) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `GamepadEffectParameters.leftTrigger`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GamepadHapticActuator.playEffect.params_leftTrigger_parameter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadEffectParametersLeftTrigger {
    _detected: (),
}

impl GamepadEffectParametersLeftTrigger {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Method":{"member":"playEffect"}},"leading":[{"Text":"dual-rumble"}],"route":[{"member":"leftTrigger","before":[["duration","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::sys::GamepadHapticActuator) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `GamepadEffectParameters.rightTrigger`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.GamepadHapticActuator.playEffect.params_rightTrigger_parameter`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadEffectParametersRightTrigger {
    _detected: (),
}

impl GamepadEffectParametersRightTrigger {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift::host(
            detect_arguments = r#"[{"call":{"Method":{"member":"playEffect"}},"leading":[{"Text":"dual-rumble"}],"route":[{"member":"rightTrigger","before":[["duration","Undefined"],["leftTrigger","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::sys::GamepadHapticActuator) -> Option<Self> {
        match target.absent {}
    }
}
