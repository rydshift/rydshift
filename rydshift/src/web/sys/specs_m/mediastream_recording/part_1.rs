// What `mediastream-recording` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl MediaRecorder {
    /// `MediaRecorder.ondataavailable`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ondataavailable"))]
    pub fn set_ondataavailable(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MediaRecorder.onpause`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpause"))]
    pub fn onpause(&self) -> JsValue {
        match self.absent {}
    }

    /// `MediaRecorder.onpause`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpause"))]
    pub fn set_onpause(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MediaRecorder.onresume`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onresume"))]
    pub fn onresume(&self) -> JsValue {
        match self.absent {}
    }

    /// `MediaRecorder.onresume`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onresume"))]
    pub fn set_onresume(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MediaRecorder.onerror`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.MediaRecorder.error_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onerror"))]
    pub fn onerror(&self, feature: crate::web::sys::features::MediaRecorderOnerror) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `MediaRecorder.onerror`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.MediaRecorder.error_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onerror"))]
    pub fn set_onerror(
        &self,
        feature: crate::web::sys::features::MediaRecorderOnerror,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `MediaRecorder.videoBitsPerSecond`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "videoBitsPerSecond"))]
    pub fn video_bits_per_second(&self) -> u32 {
        match self.absent {}
    }

    /// `MediaRecorder.audioBitsPerSecond`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "audioBitsPerSecond"))]
    pub fn audio_bits_per_second(&self) -> u32 {
        match self.absent {}
    }

    /// `MediaRecorder.audioBitrateMode`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.MediaRecorder.audioBitrateMode`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "audioBitrateMode"))]
    pub fn audio_bitrate_mode(
        &self,
        feature: crate::web::sys::features::MediaRecorderAudioBitrateMode,
    ) -> BitrateMode {
        let _ = feature;
        match self.absent {}
    }
}

impl MediaRecorder {
    /// `MediaRecorder.start`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "start", throws))]
    pub fn start(&self) -> Result<(), MediaRecorderStartError> {
        match self.absent {}
    }

    /// `MediaRecorder.start`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "start", throws))]
    pub fn start_with_timeslice(&self, timeslice: u32) -> Result<(), MediaRecorderStartError> {
        let _ = timeslice;
        match self.absent {}
    }

    /// `MediaRecorder.stop`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "stop"))]
    pub fn stop(&self) {
        match self.absent {}
    }

    /// `MediaRecorder.pause`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "pause", throws))]
    pub fn pause(&self) -> Result<(), InvalidStateError> {
        match self.absent {}
    }

    /// `MediaRecorder.resume`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "resume", throws))]
    pub fn resume(&self) -> Result<(), InvalidStateError> {
        match self.absent {}
    }

    /// `MediaRecorder.requestData`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "requestData", throws))]
    pub fn request_data(&self) -> Result<(), InvalidStateError> {
        match self.absent {}
    }

    /// `MediaRecorder.isTypeSupported`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "MediaRecorder.isTypeSupported")
    )]
    pub fn is_type_supported(scope: &Window, type_: &str) -> bool {
        let _ = type_;
        match scope.absent {}
    }
}

/// `BlobEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/BlobEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "BlobEvent"))]
pub struct BlobEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for BlobEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for BlobEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for BlobEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for BlobEvent {}

impl Handle for BlobEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for BlobEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "BlobEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
