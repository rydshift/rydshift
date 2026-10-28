// What `gamepad` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl GamepadButton {
    /// `GamepadButton.pressed`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pressed"))]
    pub fn pressed(&self) -> bool {
        match self.absent {}
    }

    /// `GamepadButton.touched`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.GamepadButton.touched`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "touched"))]
    pub fn touched(&self, feature: crate::web::sys::features::GamepadButtonTouched) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `GamepadButton.value`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "value"))]
    pub fn value(&self) -> f64 {
        match self.absent {}
    }
}

/// `GamepadHapticActuator`: [MDN](https://developer.mozilla.org/docs/Web/API/GamepadHapticActuator).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.GamepadHapticActuator`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GamepadHapticActuator"))]
pub struct GamepadHapticActuator {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GamepadHapticActuator {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GamepadHapticActuator {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GamepadHapticActuator {}

impl Handle for GamepadHapticActuator {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GamepadHapticActuator {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GamepadHapticActuator"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GamepadHapticActuator {
    /// `GamepadHapticActuator.effects`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.GamepadHapticActuator.effects`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "effects"))]
    pub fn effects(
        &self,
        feature: crate::web::sys::features::GamepadHapticActuatorEffects,
    ) -> Vec<GamepadHapticEffectType> {
        let _ = feature;
        match self.absent {}
    }

    /// `GamepadHapticActuator.playEffect`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GamepadHapticActuator.playEffect`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "playEffect", throws, promise))]
    pub fn play_effect(
        &self,
        feature: crate::web::sys::features::GamepadHapticActuatorPlayEffect,
        type_: GamepadHapticEffectType,
    ) -> Promised<Result<GamepadHapticsResult, JsError>> {
        let _ = (feature, type_);
        match self.absent {}
    }

    /// `GamepadHapticActuator.playEffect`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GamepadHapticActuator.playEffect`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "playEffect", throws, promise))]
    pub fn play_effect_with_params(
        &self,
        feature: crate::web::sys::features::GamepadHapticActuatorPlayEffect,
        type_: GamepadHapticEffectType,
        params: &GamepadEffectParameters,
    ) -> Promised<Result<GamepadHapticsResult, JsError>> {
        let _ = (feature, type_, params);
        match self.absent {}
    }

    /// `GamepadHapticActuator.reset`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GamepadHapticActuator.reset`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "reset", throws, promise))]
    pub fn reset(
        &self,
        feature: crate::web::sys::features::GamepadHapticActuatorReset,
    ) -> Promised<Result<GamepadHapticsResult, JsError>> {
        let _ = feature;
        match self.absent {}
    }
}

/// `GamepadEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/GamepadEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GamepadEvent"))]
pub struct GamepadEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for GamepadEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for GamepadEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GamepadEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GamepadEvent {}

impl Handle for GamepadEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GamepadEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GamepadEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl GamepadEvent {
    /// `new GamepadEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "GamepadEvent", throws))]
    pub fn new(scope: &Window, type_: &str) -> Result<GamepadEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new GamepadEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "GamepadEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &GamepadEventInit,
    ) -> Result<GamepadEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `GamepadEvent.gamepad`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "gamepad"))]
    pub fn gamepad(&self) -> Gamepad {
        match self.absent {}
    }
}
