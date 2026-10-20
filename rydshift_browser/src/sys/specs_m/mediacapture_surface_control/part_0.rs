// What `mediacapture-surface-control` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CaptureController {
    /// `CaptureController.getSupportedZoomLevels`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.getSupportedZoomLevels`).
    #[cfg_attr(rydshift, rydshift::host(method = "getSupportedZoomLevels", throws))]
    pub fn get_supported_zoom_levels(
        &self,
        feature: crate::features::CaptureControllerGetSupportedZoomLevels,
    ) -> Result<Vec<i32>, CaptureControllerGetSupportedZoomLevelsError> {
        let _ = feature;
        match self.absent {}
    }

    /// `CaptureController.zoomLevel`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.zoomLevel`).
    #[cfg_attr(rydshift, rydshift::host(getter = "zoomLevel"))]
    pub fn zoom_level(&self, feature: crate::features::CaptureControllerZoomLevel) -> Option<i32> {
        let _ = feature;
        match self.absent {}
    }

    /// `CaptureController.increaseZoomLevel`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.increaseZoomLevel`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "increaseZoomLevel", throws, promise)
    )]
    pub fn increase_zoom_level(
        &self,
        feature: crate::features::CaptureControllerIncreaseZoomLevel,
    ) -> Promised<Result<(), JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `CaptureController.decreaseZoomLevel`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.decreaseZoomLevel`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "decreaseZoomLevel", throws, promise)
    )]
    pub fn decrease_zoom_level(
        &self,
        feature: crate::features::CaptureControllerDecreaseZoomLevel,
    ) -> Promised<Result<(), JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `CaptureController.resetZoomLevel`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.resetZoomLevel`).
    #[cfg_attr(rydshift, rydshift::host(method = "resetZoomLevel", throws, promise))]
    pub fn reset_zoom_level(
        &self,
        feature: crate::features::CaptureControllerResetZoomLevel,
    ) -> Promised<Result<(), JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `CaptureController.onzoomlevelchange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.zoomlevelchange_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onzoomlevelchange"))]
    pub fn onzoomlevelchange(
        &self,
        feature: crate::features::CaptureControllerOnzoomlevelchange,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `CaptureController.onzoomlevelchange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.zoomlevelchange_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onzoomlevelchange"))]
    pub fn set_onzoomlevelchange(
        &self,
        feature: crate::features::CaptureControllerOnzoomlevelchange,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `CaptureController.forwardWheel`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CaptureController.forwardWheel`).
    #[cfg_attr(rydshift, rydshift::host(method = "forwardWheel", throws, promise))]
    pub fn forward_wheel(
        &self,
        feature: crate::features::CaptureControllerForwardWheel,
        element: Option<&HtmlElement>,
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, element);
        match self.absent {}
    }
}
