// What `speech-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SpeechSynthesisErrorEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/SpeechSynthesisErrorEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SpeechSynthesisErrorEvent"))]
pub struct SpeechSynthesisErrorEvent {
    pub(in crate::web::sys) parent: SpeechSynthesisEvent,
}

impl std::ops::Deref for SpeechSynthesisErrorEvent {
    type Target = SpeechSynthesisEvent;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SpeechSynthesisEvent {
        &self.parent
    }
}

impl Clone for SpeechSynthesisErrorEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SpeechSynthesisErrorEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SpeechSynthesisErrorEvent {}

impl Handle for SpeechSynthesisErrorEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SpeechSynthesisErrorEvent {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "SpeechSynthesisErrorEvent")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SpeechSynthesisErrorEvent {
    /// `new SpeechSynthesisErrorEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "SpeechSynthesisErrorEvent", throws)
    )]
    pub fn new(
        scope: &Window,
        type_: &str,
        event_init_dict: &SpeechSynthesisErrorEventInit,
    ) -> Result<SpeechSynthesisErrorEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `SpeechSynthesisErrorEvent.error`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "error"))]
    pub fn error(&self) -> SpeechSynthesisErrorCode {
        match self.absent {}
    }
}

/// `SpeechSynthesisVoice`: [MDN](https://developer.mozilla.org/docs/Web/API/SpeechSynthesisVoice).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SpeechSynthesisVoice"))]
pub struct SpeechSynthesisVoice {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SpeechSynthesisVoice {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SpeechSynthesisVoice {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SpeechSynthesisVoice {}

impl Handle for SpeechSynthesisVoice {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SpeechSynthesisVoice {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SpeechSynthesisVoice"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SpeechSynthesisVoice {
    /// `SpeechSynthesisVoice.voiceURI`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "voiceURI"))]
    pub fn voice_uri(&self) -> String {
        match self.absent {}
    }

    /// `SpeechSynthesisVoice.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `SpeechSynthesisVoice.lang`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lang"))]
    pub fn lang(&self) -> String {
        match self.absent {}
    }

    /// `SpeechSynthesisVoice.localService`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "localService"))]
    pub fn local_service(&self) -> bool {
        match self.absent {}
    }

    /// `SpeechSynthesisVoice.default`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "default"))]
    pub fn default(&self) -> bool {
        match self.absent {}
    }
}

/// The enumeration `AvailabilityStatus`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AvailabilityStatus {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "unavailable"))]
    Unavailable,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "downloadable"))]
    Downloadable,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "downloading"))]
    Downloading,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "available"))]
    Available,
}

/// The dictionary `SpeechRecognitionOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct SpeechRecognitionOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "langs"))]
    pub langs: Vec<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "processLocally"))]
    pub process_locally: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "quality"))]
    pub quality: Option<SpeechRecognitionQuality>,
}

/// The dictionary `SpeechRecognitionErrorEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct SpeechRecognitionErrorEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "error"))]
    pub error: SpeechRecognitionErrorCode,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "message"))]
    pub message: Option<String>,
}

/// The enumeration `SpeechRecognitionErrorCode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SpeechRecognitionErrorCode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "no-speech"))]
    NoSpeech,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "aborted"))]
    Aborted,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "audio-capture"))]
    AudioCapture,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "network"))]
    Network,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "not-allowed"))]
    NotAllowed,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "service-not-allowed"))]
    ServiceNotAllowed,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "language-not-supported"))]
    LanguageNotSupported,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "phrases-not-supported"))]
    PhrasesNotSupported,
}
