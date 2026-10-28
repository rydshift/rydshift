// What `beacon` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.sendBeacon`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "sendBeacon", throws))]
    pub fn send_beacon(&self, url: &str) -> Result<bool, JsError> {
        let _ = url;
        match self.absent {}
    }

    /// `Navigator.sendBeacon`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "sendBeacon", throws))]
    pub fn send_beacon_with_data(
        &self,
        url: &str,
        data: Option<BodyInit>,
    ) -> Result<bool, JsError> {
        let _ = (url, data);
        match self.absent {}
    }
}
