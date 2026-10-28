// What `capture-handle-identity` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl MediaStreamTrack {
    /// `MediaStreamTrack.getCaptureHandle`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.MediaStreamTrack.getCaptureHandle`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getCaptureHandle"))]
    pub fn get_capture_handle(
        &self,
        feature: crate::web::sys::features::MediaStreamTrackGetCaptureHandle,
    ) -> Option<CaptureHandle> {
        let _ = feature;
        match self.absent {}
    }

    /// `MediaStreamTrack.oncapturehandlechange`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.MediaStreamTrack.capturehandlechange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oncapturehandlechange"))]
    pub fn oncapturehandlechange(
        &self,
        feature: crate::web::sys::features::MediaStreamTrackOncapturehandlechange,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `MediaStreamTrack.oncapturehandlechange`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.MediaStreamTrack.capturehandlechange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oncapturehandlechange"))]
    pub fn set_oncapturehandlechange(
        &self,
        feature: crate::web::sys::features::MediaStreamTrackOncapturehandlechange,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl MediaDevices {
    /// `MediaDevices.setCaptureHandleConfig`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.MediaDevices.setCaptureHandleConfig`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setCaptureHandleConfig"))]
    pub fn set_capture_handle_config(
        &self,
        feature: crate::web::sys::features::MediaDevicesSetCaptureHandleConfig,
    ) {
        let _ = feature;
        match self.absent {}
    }

    /// `MediaDevices.setCaptureHandleConfig`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.MediaDevices.setCaptureHandleConfig`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setCaptureHandleConfig"))]
    pub fn set_capture_handle_config_with_config(
        &self,
        feature: crate::web::sys::features::MediaDevicesSetCaptureHandleConfig,
        config: &CaptureHandleConfig,
    ) {
        let _ = (feature, config);
        match self.absent {}
    }
}

/// The dictionary `CaptureHandle`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct CaptureHandle {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "origin"))]
    pub origin: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "handle"))]
    pub handle: Option<String>,
}

/// The dictionary `CaptureHandleConfig`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct CaptureHandleConfig {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "exposeOrigin"))]
    pub expose_origin: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "handle"))]
    pub handle: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "permittedOrigins"))]
    pub permitted_origins: Option<Vec<String>>,
}
