// What `speech-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SpeechRecognitionEvent {
    /// `new SpeechRecognitionEvent(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionEvent.SpeechRecognitionEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "SpeechRecognitionEvent", throws)
    )]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::SpeechRecognitionEvent,
        type_: &str,
        event_init_dict: &SpeechRecognitionEventInit,
    ) -> Result<SpeechRecognitionEvent, JsError> {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `SpeechRecognitionEvent.resultIndex`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionEvent.resultIndex`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "resultIndex"))]
    pub fn result_index(&self) -> u32 {
        match self.absent {}
    }

    /// `SpeechRecognitionEvent.results`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionEvent.results`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "results"))]
    pub fn results(&self) -> SpeechRecognitionResultList {
        match self.absent {}
    }
}

/// `SpeechGrammarList`: [MDN](https://developer.mozilla.org/docs/Web/API/SpeechGrammarList).
/// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechGrammarList`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SpeechGrammarList"))]
pub struct SpeechGrammarList {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SpeechGrammarList {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SpeechGrammarList {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SpeechGrammarList {}

impl Handle for SpeechGrammarList {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SpeechGrammarList {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SpeechGrammarList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SpeechGrammarList {
    /// `new SpeechGrammarList(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechGrammarList.SpeechGrammarList`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "SpeechGrammarList", throws)
    )]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::SpeechGrammarList,
    ) -> Result<SpeechGrammarList, JsError> {
        let _ = feature;
        match scope.absent {}
    }

    /// `SpeechGrammarList.length`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechGrammarList.length`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `SpeechGrammarList.item`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechGrammarList.item`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "item", throws))]
    pub fn item(&self, index: u32) -> Result<JsValue, JsError> {
        let _ = index;
        match self.absent {}
    }

    /// `SpeechGrammarList.addFromString`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechGrammarList.addFromString`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "addFromString", throws))]
    pub fn add_from_string(&self, string: &str) -> Result<(), JsError> {
        let _ = string;
        match self.absent {}
    }

    /// `SpeechGrammarList.addFromString`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechGrammarList.addFromString`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "addFromString", throws))]
    pub fn add_from_string_with_weight(&self, string: &str, weight: f32) -> Result<(), JsError> {
        let _ = (string, weight);
        match self.absent {}
    }
}

/// `SpeechRecognitionPhrase`: [MDN](https://developer.mozilla.org/docs/Web/API/SpeechRecognitionPhrase).
/// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognitionPhrase`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SpeechRecognitionPhrase"))]
pub struct SpeechRecognitionPhrase {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SpeechRecognitionPhrase {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SpeechRecognitionPhrase {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SpeechRecognitionPhrase {}

impl Handle for SpeechRecognitionPhrase {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SpeechRecognitionPhrase {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SpeechRecognitionPhrase"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
