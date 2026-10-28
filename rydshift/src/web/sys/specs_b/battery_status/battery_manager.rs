// What `battery-status` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `BatteryManager`: [MDN](https://developer.mozilla.org/docs/Web/API/BatteryManager).
/// Shipped by Blink, not by every engine (browser-compat-data `api.BatteryManager`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "BatteryManager"))]
pub struct BatteryManager {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for BatteryManager {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for BatteryManager {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for BatteryManager {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for BatteryManager {}

impl Handle for BatteryManager {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for BatteryManager {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "BatteryManager"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl BatteryManager {
    /// `BatteryManager.charging`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BatteryManager.charging`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "charging"))]
    pub fn charging(&self) -> bool {
        match self.absent {}
    }

    /// `BatteryManager.chargingTime`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BatteryManager.chargingTime`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "chargingTime"))]
    pub fn charging_time(
        &self,
        feature: crate::web::sys::features::BatteryManagerChargingTime,
    ) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `BatteryManager.dischargingTime`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BatteryManager.dischargingTime`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "dischargingTime"))]
    pub fn discharging_time(
        &self,
        feature: crate::web::sys::features::BatteryManagerDischargingTime,
    ) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `BatteryManager.level`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BatteryManager.level`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "level"))]
    pub fn level(&self) -> f64 {
        match self.absent {}
    }

    /// `BatteryManager.onchargingchange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BatteryManager.chargingchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onchargingchange"))]
    pub fn onchargingchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `BatteryManager.onchargingchange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BatteryManager.chargingchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onchargingchange"))]
    pub fn set_onchargingchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `BatteryManager.onchargingtimechange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BatteryManager.chargingtimechange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onchargingtimechange"))]
    pub fn onchargingtimechange(&self) -> JsValue {
        match self.absent {}
    }

    /// `BatteryManager.onchargingtimechange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BatteryManager.chargingtimechange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onchargingtimechange"))]
    pub fn set_onchargingtimechange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `BatteryManager.ondischargingtimechange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BatteryManager.dischargingtimechange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ondischargingtimechange"))]
    pub fn ondischargingtimechange(&self) -> JsValue {
        match self.absent {}
    }

    /// `BatteryManager.ondischargingtimechange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BatteryManager.dischargingtimechange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ondischargingtimechange"))]
    pub fn set_ondischargingtimechange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl BatteryManager {
    /// `BatteryManager.onlevelchange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BatteryManager.levelchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onlevelchange"))]
    pub fn onlevelchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `BatteryManager.onlevelchange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BatteryManager.levelchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onlevelchange"))]
    pub fn set_onlevelchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl Navigator {
    /// `Navigator.getBattery`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.getBattery`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getBattery", throws, promise))]
    pub fn get_battery(
        &self,
        feature: crate::web::sys::features::NavigatorGetBattery,
    ) -> Promised<Result<BatteryManager, JsError>> {
        let _ = feature;
        match self.absent {}
    }
}
