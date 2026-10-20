// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `CSSFontFeatureValuesRule.annotation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.annotation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFontFeatureValuesRuleAnnotation {
    _detected: (),
}

impl CssFontFeatureValuesRuleAnnotation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSFontFeatureValuesRule.annotation")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFeatureValuesRule.ornaments`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.ornaments`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFontFeatureValuesRuleOrnaments {
    _detected: (),
}

impl CssFontFeatureValuesRuleOrnaments {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSFontFeatureValuesRule.ornaments")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFeatureValuesRule.stylistic`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.stylistic`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFontFeatureValuesRuleStylistic {
    _detected: (),
}

impl CssFontFeatureValuesRuleStylistic {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSFontFeatureValuesRule.stylistic")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFeatureValuesRule.swash`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.swash`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFontFeatureValuesRuleSwash {
    _detected: (),
}

impl CssFontFeatureValuesRuleSwash {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSFontFeatureValuesRule.swash")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFeatureValuesRule.characterVariant`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.characterVariant`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFontFeatureValuesRuleCharacterVariant {
    _detected: (),
}

impl CssFontFeatureValuesRuleCharacterVariant {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSFontFeatureValuesRule.characterVariant")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFeatureValuesRule.styleset`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.styleset`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFontFeatureValuesRuleStyleset {
    _detected: (),
}

impl CssFontFeatureValuesRuleStyleset {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "CSSFontFeatureValuesRule.styleset")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSFontFeatureValuesMap`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesMap`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFontFeatureValuesMap {
    _detected: (),
}

impl CssFontFeatureValuesMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSFontFeatureValuesMap"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Gamepad.vibrationActuator`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Gamepad.vibrationActuator`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GamepadVibrationActuator {
    _detected: (),
}

impl GamepadVibrationActuator {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Gamepad.vibrationActuator"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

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
