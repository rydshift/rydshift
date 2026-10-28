// What `permissions` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.permissions`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "permissions", throws))]
    pub fn permissions(&self) -> Result<Permissions, JsError> {
        match self.absent {}
    }
}

impl WorkerNavigator {
    /// `WorkerNavigator.permissions`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WorkerNavigator.permissions`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "permissions"))]
    pub fn permissions(
        &self,
        feature: crate::web::sys::features::WorkerNavigatorPermissions,
    ) -> Permissions {
        let _ = feature;
        match self.absent {}
    }
}

/// `Permissions`: [MDN](https://developer.mozilla.org/docs/Web/API/Permissions).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Permissions"))]
pub struct Permissions {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Permissions {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Permissions {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Permissions {}

impl Handle for Permissions {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Permissions {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Permissions"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Permissions {
    /// `Permissions.query`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "query", throws, promise))]
    pub fn query(&self, permission_desc: &JsValue) -> Promised<Result<PermissionStatus, JsError>> {
        let _ = permission_desc;
        match self.absent {}
    }
}

/// `PermissionStatus`: [MDN](https://developer.mozilla.org/docs/Web/API/PermissionStatus).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PermissionStatus"))]
pub struct PermissionStatus {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for PermissionStatus {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for PermissionStatus {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PermissionStatus {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PermissionStatus {}

impl Handle for PermissionStatus {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PermissionStatus {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PermissionStatus"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PermissionStatus {
    /// `PermissionStatus.state`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "state"))]
    pub fn state(&self) -> PermissionState {
        match self.absent {}
    }

    /// `PermissionStatus.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `PermissionStatus.onchange`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.PermissionStatus.change_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onchange"))]
    pub fn onchange(
        &self,
        feature: crate::web::sys::features::PermissionStatusOnchange,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `PermissionStatus.onchange`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.PermissionStatus.change_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onchange"))]
    pub fn set_onchange(
        &self,
        feature: crate::web::sys::features::PermissionStatusOnchange,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// The enumeration `PermissionState`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PermissionState {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "granted"))]
    Granted,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "denied"))]
    Denied,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "prompt"))]
    Prompt,
}
