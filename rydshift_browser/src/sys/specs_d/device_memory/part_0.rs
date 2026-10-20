// What `device-memory` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.deviceMemory`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.deviceMemory`).
    #[cfg_attr(rydshift, rydshift::host(getter = "deviceMemory"))]
    pub fn device_memory(&self, feature: crate::features::NavigatorDeviceMemory) -> f64 {
        let _ = feature;
        match self.absent {}
    }
}

impl WorkerNavigator {
    /// `WorkerNavigator.deviceMemory`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.WorkerNavigator.deviceMemory`).
    #[cfg_attr(rydshift, rydshift::host(getter = "deviceMemory"))]
    pub fn device_memory(&self, feature: crate::features::WorkerNavigatorDeviceMemory) -> f64 {
        let _ = feature;
        match self.absent {}
    }
}
