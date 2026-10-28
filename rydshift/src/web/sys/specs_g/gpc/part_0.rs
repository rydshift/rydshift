// What `gpc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.globalPrivacyControl`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.Navigator.globalPrivacyControl`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "globalPrivacyControl"))]
    pub fn global_privacy_control(
        &self,
        feature: crate::web::sys::features::NavigatorGlobalPrivacyControl,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }
}

impl WorkerNavigator {
    /// `WorkerNavigator.globalPrivacyControl`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.WorkerNavigator.globalPrivacyControl`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "globalPrivacyControl"))]
    pub fn global_privacy_control(
        &self,
        feature: crate::web::sys::features::WorkerNavigatorGlobalPrivacyControl,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }
}
