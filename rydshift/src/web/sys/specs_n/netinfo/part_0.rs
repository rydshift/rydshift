// What `netinfo` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.connection`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.connection`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "connection", throws))]
    pub fn connection(
        &self,
        feature: crate::web::sys::features::NavigatorConnection,
    ) -> Result<NetworkInformation, JsError> {
        let _ = feature;
        match self.absent {}
    }
}

impl WorkerNavigator {
    /// `WorkerNavigator.connection`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WorkerNavigator.connection`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "connection", throws))]
    pub fn connection(
        &self,
        feature: crate::web::sys::features::WorkerNavigatorConnection,
    ) -> Result<NetworkInformation, JsError> {
        let _ = feature;
        match self.absent {}
    }
}

/// `NetworkInformation`: [MDN](https://developer.mozilla.org/docs/Web/API/NetworkInformation).
/// Shipped by Blink, not by every engine (browser-compat-data `api.NetworkInformation`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "NetworkInformation"))]
pub struct NetworkInformation {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for NetworkInformation {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for NetworkInformation {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for NetworkInformation {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for NetworkInformation {}

impl Handle for NetworkInformation {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for NetworkInformation {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "NetworkInformation"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl NetworkInformation {
    /// `NetworkInformation.type`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NetworkInformation.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(
        &self,
        feature: crate::web::sys::features::NetworkInformationType,
    ) -> ConnectionType {
        let _ = feature;
        match self.absent {}
    }

    /// `NetworkInformation.effectiveType`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NetworkInformation.effectiveType`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "effectiveType"))]
    pub fn effective_type(&self) -> EffectiveConnectionType {
        match self.absent {}
    }

    /// `NetworkInformation.downlinkMax`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NetworkInformation.downlinkMax`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "downlinkMax"))]
    pub fn downlink_max(
        &self,
        feature: crate::web::sys::features::NetworkInformationDownlinkMax,
    ) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `NetworkInformation.downlink`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NetworkInformation.downlink`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "downlink"))]
    pub fn downlink(&self) -> f64 {
        match self.absent {}
    }

    /// `NetworkInformation.rtt`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NetworkInformation.rtt`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rtt"))]
    pub fn rtt(&self) -> u64 {
        match self.absent {}
    }

    /// `NetworkInformation.onchange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NetworkInformation.change_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onchange"))]
    pub fn onchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `NetworkInformation.onchange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NetworkInformation.change_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onchange"))]
    pub fn set_onchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// The enumeration `ConnectionType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ConnectionType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "bluetooth"))]
    Bluetooth,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "cellular"))]
    Cellular,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "ethernet"))]
    Ethernet,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "mixed"))]
    Mixed,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "other"))]
    Other,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "unknown"))]
    Unknown,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "wifi"))]
    Wifi,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "wimax"))]
    Wimax,
}

/// The enumeration `EffectiveConnectionType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EffectiveConnectionType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "2g"))]
    Value2G,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "3g"))]
    Value3G,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "4g"))]
    Value4G,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "slow-2g"))]
    Slow2G,
}
