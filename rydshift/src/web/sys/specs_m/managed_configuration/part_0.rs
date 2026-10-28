// What `managed-configuration` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.managed`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.managed`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "managed"))]
    pub fn managed(
        &self,
        feature: crate::web::sys::features::NavigatorManaged,
    ) -> NavigatorManagedData {
        let _ = feature;
        match self.absent {}
    }
}

/// `NavigatorManagedData`: [MDN](https://developer.mozilla.org/docs/Web/API/NavigatorManagedData).
/// Shipped by Blink, not by every engine (browser-compat-data `api.NavigatorManagedData`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "NavigatorManagedData"))]
pub struct NavigatorManagedData {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for NavigatorManagedData {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for NavigatorManagedData {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for NavigatorManagedData {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for NavigatorManagedData {}

impl Handle for NavigatorManagedData {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for NavigatorManagedData {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "NavigatorManagedData"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl NavigatorManagedData {
    /// `NavigatorManagedData.getManagedConfiguration`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NavigatorManagedData.getManagedConfiguration`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getManagedConfiguration", throws, promise)
    )]
    pub fn get_managed_configuration(
        &self,
        keys: &[&str],
    ) -> Promised<Result<Vec<(String, JsValue)>, NotAllowedError>> {
        let _ = keys;
        match self.absent {}
    }

    /// `NavigatorManagedData.onmanagedconfigurationchange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NavigatorManagedData.managedconfigurationchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmanagedconfigurationchange"))]
    pub fn onmanagedconfigurationchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `NavigatorManagedData.onmanagedconfigurationchange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NavigatorManagedData.managedconfigurationchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmanagedconfigurationchange"))]
    pub fn set_onmanagedconfigurationchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
