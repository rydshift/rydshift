// What `screen-orientation` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `ScreenOrientation`: [MDN](https://developer.mozilla.org/docs/Web/API/ScreenOrientation).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "ScreenOrientation"))]
pub struct ScreenOrientation {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for ScreenOrientation {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for ScreenOrientation {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ScreenOrientation {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ScreenOrientation {}

impl Handle for ScreenOrientation {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ScreenOrientation {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "ScreenOrientation"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ScreenOrientation {
    /// `ScreenOrientation.lock`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ScreenOrientation.lock`).
    #[cfg_attr(rydshift, rydshift::host(method = "lock", throws, promise))]
    pub fn lock(
        &self,
        feature: crate::features::ScreenOrientationLock,
        orientation: OrientationLockType,
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, orientation);
        match self.absent {}
    }

    /// `ScreenOrientation.unlock`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ScreenOrientation.unlock`).
    #[cfg_attr(rydshift, rydshift::host(method = "unlock", throws))]
    pub fn unlock(
        &self,
        feature: crate::features::ScreenOrientationUnlock,
    ) -> Result<(), ScreenOrientationUnlockError> {
        let _ = feature;
        match self.absent {}
    }

    /// `ScreenOrientation.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "type", throws))]
    pub fn type_(&self) -> Result<OrientationType, JsError> {
        match self.absent {}
    }

    /// `ScreenOrientation.angle`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "angle", throws))]
    pub fn angle(&self) -> Result<u16, JsError> {
        match self.absent {}
    }

    /// `ScreenOrientation.onchange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onchange"))]
    pub fn onchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `ScreenOrientation.onchange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onchange"))]
    pub fn set_onchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl Screen {
    /// `Screen.orientation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "orientation"))]
    pub fn orientation(&self) -> ScreenOrientation {
        match self.absent {}
    }
}

/// The enumeration `OrientationLockType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum OrientationLockType {
    #[cfg_attr(rydshift, rydshift::host(value = "any"))]
    Any,
    #[cfg_attr(rydshift, rydshift::host(value = "natural"))]
    Natural,
    #[cfg_attr(rydshift, rydshift::host(value = "landscape"))]
    Landscape,
    #[cfg_attr(rydshift, rydshift::host(value = "portrait"))]
    Portrait,
    #[cfg_attr(rydshift, rydshift::host(value = "portrait-primary"))]
    PortraitPrimary,
    #[cfg_attr(rydshift, rydshift::host(value = "portrait-secondary"))]
    PortraitSecondary,
    #[cfg_attr(rydshift, rydshift::host(value = "landscape-primary"))]
    LandscapePrimary,
    #[cfg_attr(rydshift, rydshift::host(value = "landscape-secondary"))]
    LandscapeSecondary,
}

/// The enumeration `OrientationType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum OrientationType {
    #[cfg_attr(rydshift, rydshift::host(value = "portrait-primary"))]
    PortraitPrimary,
    #[cfg_attr(rydshift, rydshift::host(value = "portrait-secondary"))]
    PortraitSecondary,
    #[cfg_attr(rydshift, rydshift::host(value = "landscape-primary"))]
    LandscapePrimary,
    #[cfg_attr(rydshift, rydshift::host(value = "landscape-secondary"))]
    LandscapeSecondary,
}
