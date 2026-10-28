// What `audio-output` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlMediaElement {
    /// `HTMLMediaElement.sinkId`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMediaElement.sinkId`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sinkId"))]
    pub fn sink_id(&self, feature: crate::web::sys::features::HtmlMediaElementSinkId) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLMediaElement.setSinkId`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMediaElement.setSinkId`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setSinkId", throws, promise))]
    pub fn set_sink_id(
        &self,
        feature: crate::web::sys::features::HtmlMediaElementSetSinkId,
        sink_id: &str,
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, sink_id);
        match self.absent {}
    }
}

impl MediaDevices {
    /// `MediaDevices.selectAudioOutput`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.MediaDevices.selectAudioOutput`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "selectAudioOutput", throws, promise)
    )]
    pub fn select_audio_output(
        &self,
        feature: crate::web::sys::features::MediaDevicesSelectAudioOutput,
    ) -> Promised<Result<MediaDeviceInfo, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `MediaDevices.selectAudioOutput`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.MediaDevices.selectAudioOutput`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "selectAudioOutput", throws, promise)
    )]
    pub fn select_audio_output_with_options(
        &self,
        feature: crate::web::sys::features::MediaDevicesSelectAudioOutput,
        options: &AudioOutputOptions,
    ) -> Promised<Result<MediaDeviceInfo, JsError>> {
        let _ = (feature, options);
        match self.absent {}
    }
}

/// The dictionary `AudioOutputOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct AudioOutputOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "deviceId"))]
    pub device_id: Option<String>,
}
