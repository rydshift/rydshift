// What `savedata` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl NetworkInformation {
    /// `NetworkInformation.saveData`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.NetworkInformation.saveData`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "saveData"))]
    pub fn save_data(
        &self,
        feature: crate::web::sys::features::NetworkInformationSaveData,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }
}
