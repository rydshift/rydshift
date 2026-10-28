// What `badging` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.setAppBadge`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Navigator.setAppBadge`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setAppBadge", throws, promise))]
    pub fn set_app_badge(
        &self,
        feature: crate::web::sys::features::NavigatorSetAppBadge,
    ) -> Promised<Result<(), JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Navigator.setAppBadge`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Navigator.setAppBadge`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setAppBadge", throws, promise))]
    pub fn set_app_badge_with_contents(
        &self,
        feature: crate::web::sys::features::NavigatorSetAppBadge,
        contents: u64,
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, contents);
        match self.absent {}
    }

    /// `Navigator.clearAppBadge`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Navigator.clearAppBadge`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "clearAppBadge", throws, promise)
    )]
    pub fn clear_app_badge(
        &self,
        feature: crate::web::sys::features::NavigatorClearAppBadge,
    ) -> Promised<Result<(), JsError>> {
        let _ = feature;
        match self.absent {}
    }
}
