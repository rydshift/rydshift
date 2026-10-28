// What `device-posture` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `DevicePosture`: [MDN](https://developer.mozilla.org/docs/Web/API/DevicePosture).
/// Shipped by Blink, not by every engine (browser-compat-data `api.DevicePosture`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "DevicePosture"))]
pub struct DevicePosture {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for DevicePosture {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for DevicePosture {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DevicePosture {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DevicePosture {}

impl Handle for DevicePosture {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DevicePosture {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "DevicePosture"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DevicePosture {
    /// `DevicePosture.type`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.DevicePosture.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> DevicePostureType {
        match self.absent {}
    }

    /// `DevicePosture.onchange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.DevicePosture.change_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onchange"))]
    pub fn onchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `DevicePosture.onchange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.DevicePosture.change_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onchange"))]
    pub fn set_onchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl Navigator {
    /// `Navigator.devicePosture`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.devicePosture`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "devicePosture"))]
    pub fn device_posture(
        &self,
        feature: crate::web::sys::features::NavigatorDevicePosture,
    ) -> DevicePosture {
        let _ = feature;
        match self.absent {}
    }
}

/// The enumeration `DevicePostureType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum DevicePostureType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "continuous"))]
    Continuous,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "folded"))]
    Folded,
}
