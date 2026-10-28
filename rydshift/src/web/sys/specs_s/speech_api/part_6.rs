// What `speech-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SpeechRecognitionPhrase {
    /// `new SpeechRecognitionPhrase(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognitionPhrase.SpeechRecognitionPhrase`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "SpeechRecognitionPhrase", throws)
    )]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::SpeechRecognitionPhrase,
        phrase: &str,
    ) -> Result<SpeechRecognitionPhrase, SyntaxError> {
        let _ = (feature, phrase);
        match scope.absent {}
    }

    /// `new SpeechRecognitionPhrase(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognitionPhrase.SpeechRecognitionPhrase`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "SpeechRecognitionPhrase", throws)
    )]
    pub fn new_with_boost(
        scope: &Window,
        feature: crate::web::sys::features::SpeechRecognitionPhrase,
        phrase: &str,
        boost: f32,
    ) -> Result<SpeechRecognitionPhrase, SyntaxError> {
        let _ = (feature, phrase, boost);
        match scope.absent {}
    }

    /// `SpeechRecognitionPhrase.phrase`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognitionPhrase.phrase`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "phrase"))]
    pub fn phrase(&self) -> String {
        match self.absent {}
    }

    /// `SpeechRecognitionPhrase.boost`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognitionPhrase.boost`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "boost"))]
    pub fn boost(&self) -> f32 {
        match self.absent {}
    }
}

/// `SpeechSynthesis`: [MDN](https://developer.mozilla.org/docs/Web/API/SpeechSynthesis).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SpeechSynthesis"))]
pub struct SpeechSynthesis {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for SpeechSynthesis {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for SpeechSynthesis {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SpeechSynthesis {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SpeechSynthesis {}

impl Handle for SpeechSynthesis {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SpeechSynthesis {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SpeechSynthesis"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SpeechSynthesis {
    /// `SpeechSynthesis.pending`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pending"))]
    pub fn pending(&self) -> bool {
        match self.absent {}
    }

    /// `SpeechSynthesis.speaking`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "speaking"))]
    pub fn speaking(&self) -> bool {
        match self.absent {}
    }

    /// `SpeechSynthesis.paused`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "paused"))]
    pub fn paused(&self) -> bool {
        match self.absent {}
    }

    /// `SpeechSynthesis.onvoiceschanged`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onvoiceschanged"))]
    pub fn onvoiceschanged(&self) -> JsValue {
        match self.absent {}
    }

    /// `SpeechSynthesis.onvoiceschanged`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onvoiceschanged"))]
    pub fn set_onvoiceschanged(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SpeechSynthesis.speak`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "speak"))]
    pub fn speak(&self, utterance: &SpeechSynthesisUtterance) {
        let _ = utterance;
        match self.absent {}
    }

    /// `SpeechSynthesis.cancel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "cancel"))]
    pub fn cancel(&self) {
        match self.absent {}
    }

    /// `SpeechSynthesis.pause`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "pause"))]
    pub fn pause(&self) {
        match self.absent {}
    }

    /// `SpeechSynthesis.resume`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "resume"))]
    pub fn resume(&self) {
        match self.absent {}
    }

    /// `SpeechSynthesis.getVoices`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getVoices"))]
    pub fn get_voices(&self) -> Vec<SpeechSynthesisVoice> {
        match self.absent {}
    }
}
