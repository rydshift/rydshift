// What `idle-detection` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `IdleDetector`: [MDN](https://developer.mozilla.org/docs/Web/API/IdleDetector).
/// Shipped by Blink, not by every engine (browser-compat-data `api.IdleDetector`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "IdleDetector"))]
pub struct IdleDetector {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for IdleDetector {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for IdleDetector {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for IdleDetector {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for IdleDetector {}

impl Handle for IdleDetector {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for IdleDetector {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "IdleDetector"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl IdleDetector {
    /// `new IdleDetector(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.IdleDetector.IdleDetector`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "IdleDetector"))]
    pub fn new(scope: &Global, feature: crate::web::sys::features::IdleDetector) -> IdleDetector {
        let _ = feature;
        match scope.absent {}
    }

    /// `IdleDetector.userState`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.IdleDetector.userState`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "userState"))]
    pub fn user_state(&self) -> Option<UserIdleState> {
        match self.absent {}
    }

    /// `IdleDetector.screenState`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.IdleDetector.screenState`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "screenState"))]
    pub fn screen_state(&self) -> Option<ScreenIdleState> {
        match self.absent {}
    }

    /// `IdleDetector.onchange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.IdleDetector.change_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onchange"))]
    pub fn onchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `IdleDetector.onchange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.IdleDetector.change_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onchange"))]
    pub fn set_onchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `IdleDetector.requestPermission`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.IdleDetector.requestPermission_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "IdleDetector.requestPermission", throws, promise)
    )]
    pub fn request_permission(
        scope: &Global,
        feature: crate::web::sys::features::IdleDetector,
    ) -> Promised<Result<PermissionState, JsError>> {
        let _ = feature;
        match scope.absent {}
    }

    /// `IdleDetector.start`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.IdleDetector.start`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "start", throws, promise))]
    pub fn start(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `IdleDetector.start`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.IdleDetector.start`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "start", throws, promise))]
    pub fn start_with_options(&self, options: &IdleOptions) -> Promised<Result<(), JsError>> {
        let _ = options;
        match self.absent {}
    }
}

/// The enumeration `UserIdleState`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UserIdleState {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "active"))]
    Active,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "idle"))]
    Idle,
}

/// The enumeration `ScreenIdleState`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ScreenIdleState {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "locked"))]
    Locked,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "unlocked"))]
    Unlocked,
}

/// The dictionary `IdleOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct IdleOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "threshold"))]
    pub threshold: Option<u64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "signal"))]
    pub signal: Option<AbortSignal>,
}
