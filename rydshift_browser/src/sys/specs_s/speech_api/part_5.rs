// What `speech-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SpeechRecognitionEvent {
    /// `new SpeechRecognitionEvent(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionEvent.SpeechRecognitionEvent`).
    #[cfg_attr(
        rydshift,
        rydshift::host(constructor = "SpeechRecognitionEvent", throws)
    )]
    pub fn new(
        scope: &Window,
        feature: crate::features::SpeechRecognitionEvent,
        type_: &str,
        event_init_dict: &SpeechRecognitionEventInit,
    ) -> Result<SpeechRecognitionEvent, JsError> {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `SpeechRecognitionEvent.resultIndex`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionEvent.resultIndex`).
    #[cfg_attr(rydshift, rydshift::host(getter = "resultIndex"))]
    pub fn result_index(&self) -> u32 {
        match self.absent {}
    }

    /// `SpeechRecognitionEvent.results`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionEvent.results`).
    #[cfg_attr(rydshift, rydshift::host(getter = "results"))]
    pub fn results(&self) -> SpeechRecognitionResultList {
        match self.absent {}
    }
}

/// `SpeechGrammarList`: [MDN](https://developer.mozilla.org/docs/Web/API/SpeechGrammarList).
/// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechGrammarList`).
#[cfg_attr(rydshift, rydshift::host(interface = "SpeechGrammarList"))]
pub struct SpeechGrammarList {
    pub(in crate::sys) absent: Absent,
}

impl Clone for SpeechGrammarList {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SpeechGrammarList {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SpeechGrammarList {}

impl Handle for SpeechGrammarList {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SpeechGrammarList {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SpeechGrammarList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SpeechGrammarList {
    /// `new SpeechGrammarList(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechGrammarList.SpeechGrammarList`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "SpeechGrammarList", throws))]
    pub fn new(
        scope: &Window,
        feature: crate::features::SpeechGrammarList,
    ) -> Result<SpeechGrammarList, JsError> {
        let _ = feature;
        match scope.absent {}
    }

    /// `SpeechGrammarList.length`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechGrammarList.length`).
    #[cfg_attr(rydshift, rydshift::host(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `SpeechGrammarList.item`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechGrammarList.item`).
    #[cfg_attr(rydshift, rydshift::host(method = "item", throws))]
    pub fn item(&self, index: u32) -> Result<JsValue, JsError> {
        let _ = index;
        match self.absent {}
    }

    /// `SpeechGrammarList.addFromString`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechGrammarList.addFromString`).
    #[cfg_attr(rydshift, rydshift::host(method = "addFromString", throws))]
    pub fn add_from_string(&self, string: &str) -> Result<(), JsError> {
        let _ = string;
        match self.absent {}
    }

    /// `SpeechGrammarList.addFromString`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechGrammarList.addFromString`).
    #[cfg_attr(rydshift, rydshift::host(method = "addFromString", throws))]
    pub fn add_from_string_with_weight(&self, string: &str, weight: f32) -> Result<(), JsError> {
        let _ = (string, weight);
        match self.absent {}
    }
}

/// `SpeechRecognitionPhrase`: [MDN](https://developer.mozilla.org/docs/Web/API/SpeechRecognitionPhrase).
/// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognitionPhrase`).
#[cfg_attr(rydshift, rydshift::host(interface = "SpeechRecognitionPhrase"))]
pub struct SpeechRecognitionPhrase {
    pub(in crate::sys) absent: Absent,
}

impl Clone for SpeechRecognitionPhrase {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SpeechRecognitionPhrase {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SpeechRecognitionPhrase {}

impl Handle for SpeechRecognitionPhrase {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SpeechRecognitionPhrase {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SpeechRecognitionPhrase"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
