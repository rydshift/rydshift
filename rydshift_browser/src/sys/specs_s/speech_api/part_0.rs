// What `speech-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Window {
    /// `Window.speechSynthesis`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "speechSynthesis", throws))]
    pub fn speech_synthesis(&self) -> Result<SpeechSynthesis, JsError> {
        match self.absent {}
    }
}

/// `SpeechRecognition`: [MDN](https://developer.mozilla.org/docs/Web/API/SpeechRecognition).
/// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition`).
#[cfg_attr(rydshift, rydshift::host(interface = "SpeechRecognition"))]
pub struct SpeechRecognition {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for SpeechRecognition {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for SpeechRecognition {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SpeechRecognition {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SpeechRecognition {}

impl Handle for SpeechRecognition {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SpeechRecognition {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SpeechRecognition"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SpeechRecognition {
    /// `new SpeechRecognition(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.SpeechRecognition`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "SpeechRecognition", throws))]
    pub fn new(
        scope: &Window,
        feature: crate::features::SpeechRecognition,
    ) -> Result<SpeechRecognition, JsError> {
        let _ = feature;
        match scope.absent {}
    }

    /// `SpeechRecognition.grammars`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.grammars`).
    #[cfg_attr(rydshift, rydshift::host(getter = "grammars"))]
    pub fn grammars(&self) -> SpeechGrammarList {
        match self.absent {}
    }

    /// `SpeechRecognition.grammars`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.grammars`).
    #[cfg_attr(rydshift, rydshift::host(setter = "grammars"))]
    pub fn set_grammars(&self, value: &SpeechGrammarList) {
        let _ = value;
        match self.absent {}
    }

    /// `SpeechRecognition.lang`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.lang`).
    #[cfg_attr(rydshift, rydshift::host(getter = "lang"))]
    pub fn lang(&self) -> String {
        match self.absent {}
    }

    /// `SpeechRecognition.lang`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.lang`).
    #[cfg_attr(rydshift, rydshift::host(setter = "lang"))]
    pub fn set_lang(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `SpeechRecognition.continuous`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.continuous`).
    #[cfg_attr(rydshift, rydshift::host(getter = "continuous", throws))]
    pub fn continuous(
        &self,
        feature: crate::features::SpeechRecognitionContinuous,
    ) -> Result<bool, JsError> {
        let _ = feature;
        match self.absent {}
    }

    /// `SpeechRecognition.continuous`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.continuous`).
    #[cfg_attr(rydshift, rydshift::host(setter = "continuous", throws))]
    pub fn set_continuous(
        &self,
        feature: crate::features::SpeechRecognitionContinuous,
        value: bool,
    ) -> Result<(), JsError> {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SpeechRecognition.interimResults`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.interimResults`).
    #[cfg_attr(rydshift, rydshift::host(getter = "interimResults"))]
    pub fn interim_results(&self) -> bool {
        match self.absent {}
    }

    /// `SpeechRecognition.interimResults`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.interimResults`).
    #[cfg_attr(rydshift, rydshift::host(setter = "interimResults"))]
    pub fn set_interim_results(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SpeechRecognition.unspokenPunctuation`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.unspokenPunctuation`).
    #[cfg_attr(rydshift, rydshift::host(getter = "unspokenPunctuation"))]
    pub fn unspoken_punctuation(
        &self,
        feature: crate::features::SpeechRecognitionUnspokenPunctuation,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }
}
