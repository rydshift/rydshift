// What `netinfo` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `NetworkInformation`: [MDN](https://developer.mozilla.org/docs/Web/API/NetworkInformation).
/// Shipped by Blink, not by every engine (browser-compat-data `api.NetworkInformation`).
#[cfg_attr(rydshift, rydshift::host(interface = "NetworkInformation"))]
pub struct NetworkInformation {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for NetworkInformation {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for NetworkInformation {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for NetworkInformation {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for NetworkInformation {}

impl Handle for NetworkInformation {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for NetworkInformation {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "NetworkInformation"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl NetworkInformation {
    /// `NetworkInformation.type`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NetworkInformation.type`).
    #[cfg_attr(rydshift, rydshift::host(getter = "type"))]
    pub fn type_(&self, feature: crate::features::NetworkInformationType) -> ConnectionType {
        let _ = feature;
        match self.absent {}
    }

    /// `NetworkInformation.effectiveType`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NetworkInformation.effectiveType`).
    #[cfg_attr(rydshift, rydshift::host(getter = "effectiveType"))]
    pub fn effective_type(&self) -> EffectiveConnectionType {
        match self.absent {}
    }

    /// `NetworkInformation.downlinkMax`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NetworkInformation.downlinkMax`).
    #[cfg_attr(rydshift, rydshift::host(getter = "downlinkMax"))]
    pub fn downlink_max(&self, feature: crate::features::NetworkInformationDownlinkMax) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `NetworkInformation.downlink`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NetworkInformation.downlink`).
    #[cfg_attr(rydshift, rydshift::host(getter = "downlink"))]
    pub fn downlink(&self) -> f64 {
        match self.absent {}
    }

    /// `NetworkInformation.rtt`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NetworkInformation.rtt`).
    #[cfg_attr(rydshift, rydshift::host(getter = "rtt"))]
    pub fn rtt(&self) -> u64 {
        match self.absent {}
    }

    /// `NetworkInformation.onchange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NetworkInformation.change_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onchange"))]
    pub fn onchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `NetworkInformation.onchange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NetworkInformation.change_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onchange"))]
    pub fn set_onchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl Navigator {
    /// `Navigator.connection`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.connection`).
    #[cfg_attr(rydshift, rydshift::host(getter = "connection", throws))]
    pub fn connection(
        &self,
        feature: crate::features::NavigatorConnection,
    ) -> Result<NetworkInformation, JsError> {
        let _ = feature;
        match self.absent {}
    }
}

impl WorkerNavigator {
    /// `WorkerNavigator.connection`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WorkerNavigator.connection`).
    #[cfg_attr(rydshift, rydshift::host(getter = "connection", throws))]
    pub fn connection(
        &self,
        feature: crate::features::WorkerNavigatorConnection,
    ) -> Result<NetworkInformation, JsError> {
        let _ = feature;
        match self.absent {}
    }
}

/// The enumeration `ConnectionType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ConnectionType {
    #[cfg_attr(rydshift, rydshift::host(value = "bluetooth"))]
    Bluetooth,
    #[cfg_attr(rydshift, rydshift::host(value = "cellular"))]
    Cellular,
    #[cfg_attr(rydshift, rydshift::host(value = "ethernet"))]
    Ethernet,
    #[cfg_attr(rydshift, rydshift::host(value = "mixed"))]
    Mixed,
    #[cfg_attr(rydshift, rydshift::host(value = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift::host(value = "other"))]
    Other,
    #[cfg_attr(rydshift, rydshift::host(value = "unknown"))]
    Unknown,
    #[cfg_attr(rydshift, rydshift::host(value = "wifi"))]
    Wifi,
    #[cfg_attr(rydshift, rydshift::host(value = "wimax"))]
    Wimax,
}

/// The enumeration `EffectiveConnectionType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum EffectiveConnectionType {
    #[cfg_attr(rydshift, rydshift::host(value = "2g"))]
    Value2G,
    #[cfg_attr(rydshift, rydshift::host(value = "3g"))]
    Value3G,
    #[cfg_attr(rydshift, rydshift::host(value = "4g"))]
    Value4G,
    #[cfg_attr(rydshift, rydshift::host(value = "slow-2g"))]
    Slow2G,
}
