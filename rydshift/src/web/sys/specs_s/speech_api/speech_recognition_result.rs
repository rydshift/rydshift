// What `speech-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SpeechRecognitionResult`: [MDN](https://developer.mozilla.org/docs/Web/API/SpeechRecognitionResult).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionResult`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SpeechRecognitionResult"))]
pub struct SpeechRecognitionResult {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SpeechRecognitionResult {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SpeechRecognitionResult {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SpeechRecognitionResult {}

impl Handle for SpeechRecognitionResult {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SpeechRecognitionResult {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SpeechRecognitionResult"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SpeechRecognitionResult {
    /// `SpeechRecognitionResult.length`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionResult.length`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `SpeechRecognitionResult.item`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionResult.item`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "item"))]
    pub fn item(&self, index: u32) -> Option<SpeechRecognitionAlternative> {
        let _ = index;
        match self.absent {}
    }

    /// `SpeechRecognitionResult.isFinal`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionResult.isFinal`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "isFinal"))]
    pub fn is_final(&self) -> bool {
        match self.absent {}
    }
}

/// `SpeechRecognitionResultList`: [MDN](https://developer.mozilla.org/docs/Web/API/SpeechRecognitionResultList).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionResultList`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "SpeechRecognitionResultList")
)]
pub struct SpeechRecognitionResultList {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SpeechRecognitionResultList {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SpeechRecognitionResultList {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SpeechRecognitionResultList {}

impl Handle for SpeechRecognitionResultList {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SpeechRecognitionResultList {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "SpeechRecognitionResultList")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SpeechRecognitionResultList {
    /// `SpeechRecognitionResultList.length`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionResultList.length`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `SpeechRecognitionResultList.item`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionResultList.item`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "item"))]
    pub fn item(&self, index: u32) -> Option<SpeechRecognitionResult> {
        let _ = index;
        match self.absent {}
    }
}

/// `SpeechRecognitionEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/SpeechRecognitionEvent).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SpeechRecognitionEvent"))]
pub struct SpeechRecognitionEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for SpeechRecognitionEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for SpeechRecognitionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SpeechRecognitionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SpeechRecognitionEvent {}

impl Handle for SpeechRecognitionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SpeechRecognitionEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SpeechRecognitionEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
