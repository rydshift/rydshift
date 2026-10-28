// What `speech-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `SpeechRecognitionEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct SpeechRecognitionEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "resultIndex"))]
    pub result_index: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "results"))]
    pub results: SpeechRecognitionResultList,
}

/// The dictionary `SpeechSynthesisEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct SpeechSynthesisEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "utterance"))]
    pub utterance: SpeechSynthesisUtterance,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "charIndex"))]
    pub char_index: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "charLength"))]
    pub char_length: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "elapsedTime"))]
    pub elapsed_time: Option<f32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "name"))]
    pub name: Option<String>,
}

/// The dictionary `SpeechSynthesisErrorEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct SpeechSynthesisErrorEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "utterance"))]
    pub utterance: SpeechSynthesisUtterance,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "charIndex"))]
    pub char_index: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "charLength"))]
    pub char_length: Option<u32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "elapsedTime"))]
    pub elapsed_time: Option<f32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "name"))]
    pub name: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "error"))]
    pub error: SpeechSynthesisErrorCode,
}

/// The enumeration `SpeechSynthesisErrorCode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SpeechSynthesisErrorCode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "canceled"))]
    Canceled,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "interrupted"))]
    Interrupted,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "audio-busy"))]
    AudioBusy,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "audio-hardware"))]
    AudioHardware,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "network"))]
    Network,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "synthesis-unavailable"))]
    SynthesisUnavailable,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "synthesis-failed"))]
    SynthesisFailed,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "language-unavailable"))]
    LanguageUnavailable,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "voice-unavailable"))]
    VoiceUnavailable,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "text-too-long"))]
    TextTooLong,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "invalid-argument"))]
    InvalidArgument,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "not-allowed"))]
    NotAllowed,
}

/// The enumeration `SpeechRecognitionQuality`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SpeechRecognitionQuality {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "command"))]
    Command,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "dictation"))]
    Dictation,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "conversation"))]
    Conversation,
}
