// What `speech-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SpeechRecognition {
    /// `SpeechRecognition.onerror`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.error_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onerror"))]
    pub fn set_onerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SpeechRecognition.onstart`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.start_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onstart"))]
    pub fn onstart(&self) -> JsValue {
        match self.absent {}
    }

    /// `SpeechRecognition.onstart`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.start_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onstart"))]
    pub fn set_onstart(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SpeechRecognition.onend`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.end_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onend"))]
    pub fn onend(&self) -> JsValue {
        match self.absent {}
    }

    /// `SpeechRecognition.onend`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.end_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onend"))]
    pub fn set_onend(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `SpeechRecognitionErrorEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/SpeechRecognitionErrorEvent).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionErrorEvent`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "SpeechRecognitionErrorEvent")
)]
pub struct SpeechRecognitionErrorEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for SpeechRecognitionErrorEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for SpeechRecognitionErrorEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SpeechRecognitionErrorEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SpeechRecognitionErrorEvent {}

impl Handle for SpeechRecognitionErrorEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SpeechRecognitionErrorEvent {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "SpeechRecognitionErrorEvent")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SpeechRecognitionErrorEvent {
    /// `new SpeechRecognitionErrorEvent(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionErrorEvent.SpeechRecognitionErrorEvent`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "SpeechRecognitionErrorEvent")
    )]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::SpeechRecognitionErrorEvent,
        type_: &str,
        event_init_dict: &SpeechRecognitionErrorEventInit,
    ) -> SpeechRecognitionErrorEvent {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `SpeechRecognitionErrorEvent.error`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionErrorEvent.error`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "error"))]
    pub fn error(&self) -> SpeechRecognitionErrorCode {
        match self.absent {}
    }

    /// `SpeechRecognitionErrorEvent.message`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionErrorEvent.message`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "message"))]
    pub fn message(&self) -> String {
        match self.absent {}
    }
}

/// `SpeechRecognitionAlternative`: [MDN](https://developer.mozilla.org/docs/Web/API/SpeechRecognitionAlternative).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionAlternative`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "SpeechRecognitionAlternative")
)]
pub struct SpeechRecognitionAlternative {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for SpeechRecognitionAlternative {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SpeechRecognitionAlternative {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SpeechRecognitionAlternative {}

impl Handle for SpeechRecognitionAlternative {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SpeechRecognitionAlternative {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "SpeechRecognitionAlternative")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SpeechRecognitionAlternative {
    /// `SpeechRecognitionAlternative.transcript`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionAlternative.transcript`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "transcript"))]
    pub fn transcript(&self) -> String {
        match self.absent {}
    }

    /// `SpeechRecognitionAlternative.confidence`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SpeechRecognitionAlternative.confidence`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "confidence"))]
    pub fn confidence(&self) -> f32 {
        match self.absent {}
    }
}
