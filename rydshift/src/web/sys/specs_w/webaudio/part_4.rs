// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl OfflineAudioContext {
    /// `new OfflineAudioContext(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "OfflineAudioContext", throws)
    )]
    pub fn new_with_offline_audio_context_options(
        scope: &Window,
        context_options: &OfflineAudioContextOptions,
    ) -> Result<OfflineAudioContext, JsError> {
        let _ = context_options;
        match scope.absent {}
    }

    /// `new OfflineAudioContext(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "OfflineAudioContext", throws)
    )]
    pub fn new_with_unsigned_long_and_unsigned_long_and_float(
        scope: &Window,
        number_of_channels: u32,
        length: u32,
        sample_rate: f32,
    ) -> Result<OfflineAudioContext, JsError> {
        let _ = (number_of_channels, length, sample_rate);
        match scope.absent {}
    }

    /// `OfflineAudioContext.startRendering`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "startRendering", throws, promise)
    )]
    pub fn start_rendering(&self) -> Promised<Result<AudioBuffer, JsError>> {
        match self.absent {}
    }

    /// `OfflineAudioContext.startRendering`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "startRendering", throws, promise)
    )]
    pub fn start_rendering_with_chunk_size(
        &self,
        chunk_size: Option<u32>,
    ) -> Promised<Result<AudioBuffer, JsError>> {
        let _ = chunk_size;
        match self.absent {}
    }

    /// `OfflineAudioContext.resume`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.OfflineAudioContext.resume`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "resume", throws, promise))]
    pub fn resume(
        &self,
        feature: crate::web::sys::features::OfflineAudioContextResume,
    ) -> Promised<Result<(), JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `OfflineAudioContext.suspend`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.OfflineAudioContext.suspend`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "suspend", throws, promise))]
    pub fn suspend(
        &self,
        feature: crate::web::sys::features::OfflineAudioContextSuspend,
        suspend_time: f64,
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, suspend_time);
        match self.absent {}
    }

    /// `OfflineAudioContext.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> Option<u32> {
        match self.absent {}
    }

    /// `OfflineAudioContext.oncomplete`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oncomplete"))]
    pub fn oncomplete(&self) -> JsValue {
        match self.absent {}
    }

    /// `OfflineAudioContext.oncomplete`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oncomplete"))]
    pub fn set_oncomplete(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `OfflineAudioCompletionEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/OfflineAudioCompletionEvent).
/// Baseline widely available.
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "OfflineAudioCompletionEvent")
)]
pub struct OfflineAudioCompletionEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for OfflineAudioCompletionEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for OfflineAudioCompletionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for OfflineAudioCompletionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for OfflineAudioCompletionEvent {}

impl Handle for OfflineAudioCompletionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for OfflineAudioCompletionEvent {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "OfflineAudioCompletionEvent")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl OfflineAudioCompletionEvent {
    /// `new OfflineAudioCompletionEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "OfflineAudioCompletionEvent", throws)
    )]
    pub fn new(
        scope: &Window,
        type_: &str,
        event_init_dict: &OfflineAudioCompletionEventInit,
    ) -> Result<OfflineAudioCompletionEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `OfflineAudioCompletionEvent.renderedBuffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "renderedBuffer"))]
    pub fn rendered_buffer(&self) -> AudioBuffer {
        match self.absent {}
    }
}

/// `AudioBuffer`: [MDN](https://developer.mozilla.org/docs/Web/API/AudioBuffer).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AudioBuffer"))]
pub struct AudioBuffer {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for AudioBuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AudioBuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AudioBuffer {}

impl Handle for AudioBuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AudioBuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AudioBuffer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
