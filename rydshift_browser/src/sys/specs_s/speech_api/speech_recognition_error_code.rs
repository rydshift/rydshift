// What `speech-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `SpeechRecognitionErrorCode`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SpeechRecognitionErrorCode {
    #[cfg_attr(rydshift, rydshift::host(value = "no-speech"))]
    NoSpeech,
    #[cfg_attr(rydshift, rydshift::host(value = "aborted"))]
    Aborted,
    #[cfg_attr(rydshift, rydshift::host(value = "audio-capture"))]
    AudioCapture,
    #[cfg_attr(rydshift, rydshift::host(value = "network"))]
    Network,
    #[cfg_attr(rydshift, rydshift::host(value = "not-allowed"))]
    NotAllowed,
    #[cfg_attr(rydshift, rydshift::host(value = "service-not-allowed"))]
    ServiceNotAllowed,
    #[cfg_attr(rydshift, rydshift::host(value = "language-not-supported"))]
    LanguageNotSupported,
    #[cfg_attr(rydshift, rydshift::host(value = "phrases-not-supported"))]
    PhrasesNotSupported,
}

/// The dictionary `SpeechRecognitionEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct SpeechRecognitionEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "resultIndex"))]
    pub result_index: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "results"))]
    pub results: SpeechRecognitionResultList,
}

/// The dictionary `SpeechSynthesisEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct SpeechSynthesisEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "utterance"))]
    pub utterance: SpeechSynthesisUtterance,
    #[cfg_attr(rydshift, rydshift::host(member = "charIndex"))]
    pub char_index: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "charLength"))]
    pub char_length: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "elapsedTime"))]
    pub elapsed_time: Option<f32>,
    #[cfg_attr(rydshift, rydshift::host(member = "name"))]
    pub name: Option<String>,
}

/// The dictionary `SpeechSynthesisErrorEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct SpeechSynthesisErrorEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "utterance"))]
    pub utterance: SpeechSynthesisUtterance,
    #[cfg_attr(rydshift, rydshift::host(member = "charIndex"))]
    pub char_index: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "charLength"))]
    pub char_length: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "elapsedTime"))]
    pub elapsed_time: Option<f32>,
    #[cfg_attr(rydshift, rydshift::host(member = "name"))]
    pub name: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "error"))]
    pub error: SpeechSynthesisErrorCode,
}

/// The enumeration `SpeechSynthesisErrorCode`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SpeechSynthesisErrorCode {
    #[cfg_attr(rydshift, rydshift::host(value = "canceled"))]
    Canceled,
    #[cfg_attr(rydshift, rydshift::host(value = "interrupted"))]
    Interrupted,
    #[cfg_attr(rydshift, rydshift::host(value = "audio-busy"))]
    AudioBusy,
    #[cfg_attr(rydshift, rydshift::host(value = "audio-hardware"))]
    AudioHardware,
    #[cfg_attr(rydshift, rydshift::host(value = "network"))]
    Network,
    #[cfg_attr(rydshift, rydshift::host(value = "synthesis-unavailable"))]
    SynthesisUnavailable,
    #[cfg_attr(rydshift, rydshift::host(value = "synthesis-failed"))]
    SynthesisFailed,
    #[cfg_attr(rydshift, rydshift::host(value = "language-unavailable"))]
    LanguageUnavailable,
    #[cfg_attr(rydshift, rydshift::host(value = "voice-unavailable"))]
    VoiceUnavailable,
    #[cfg_attr(rydshift, rydshift::host(value = "text-too-long"))]
    TextTooLong,
    #[cfg_attr(rydshift, rydshift::host(value = "invalid-argument"))]
    InvalidArgument,
    #[cfg_attr(rydshift, rydshift::host(value = "not-allowed"))]
    NotAllowed,
}

/// The enumeration `SpeechRecognitionQuality`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SpeechRecognitionQuality {
    #[cfg_attr(rydshift, rydshift::host(value = "command"))]
    Command,
    #[cfg_attr(rydshift, rydshift::host(value = "dictation"))]
    Dictation,
    #[cfg_attr(rydshift, rydshift::host(value = "conversation"))]
    Conversation,
}
