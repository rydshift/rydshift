// What `speech-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SpeechSynthesisUtterance {
    /// `SpeechSynthesisUtterance.onpause`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpause"))]
    pub fn onpause(&self) -> JsValue {
        match self.absent {}
    }

    /// `SpeechSynthesisUtterance.onpause`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpause"))]
    pub fn set_onpause(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SpeechSynthesisUtterance.onresume`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onresume"))]
    pub fn onresume(&self) -> JsValue {
        match self.absent {}
    }

    /// `SpeechSynthesisUtterance.onresume`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onresume"))]
    pub fn set_onresume(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SpeechSynthesisUtterance.onmark`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmark"))]
    pub fn onmark(&self) -> JsValue {
        match self.absent {}
    }

    /// `SpeechSynthesisUtterance.onmark`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmark"))]
    pub fn set_onmark(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SpeechSynthesisUtterance.onboundary`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SpeechSynthesisUtterance.boundary_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onboundary"))]
    pub fn onboundary(
        &self,
        feature: crate::web::sys::features::SpeechSynthesisUtteranceOnboundary,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SpeechSynthesisUtterance.onboundary`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SpeechSynthesisUtterance.boundary_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onboundary"))]
    pub fn set_onboundary(
        &self,
        feature: crate::web::sys::features::SpeechSynthesisUtteranceOnboundary,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `SpeechSynthesisEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/SpeechSynthesisEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SpeechSynthesisEvent"))]
pub struct SpeechSynthesisEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for SpeechSynthesisEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for SpeechSynthesisEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SpeechSynthesisEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SpeechSynthesisEvent {}

impl Handle for SpeechSynthesisEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SpeechSynthesisEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SpeechSynthesisEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SpeechSynthesisEvent {
    /// `new SpeechSynthesisEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "SpeechSynthesisEvent", throws)
    )]
    pub fn new(
        scope: &Window,
        type_: &str,
        event_init_dict: &SpeechSynthesisEventInit,
    ) -> Result<SpeechSynthesisEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `SpeechSynthesisEvent.utterance`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "utterance"))]
    pub fn utterance(&self) -> SpeechSynthesisUtterance {
        match self.absent {}
    }

    /// `SpeechSynthesisEvent.charIndex`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "charIndex"))]
    pub fn char_index(&self) -> u32 {
        match self.absent {}
    }

    /// `SpeechSynthesisEvent.charLength`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "charLength"))]
    pub fn char_length(&self) -> u32 {
        match self.absent {}
    }

    /// `SpeechSynthesisEvent.elapsedTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "elapsedTime"))]
    pub fn elapsed_time(&self) -> f32 {
        match self.absent {}
    }

    /// `SpeechSynthesisEvent.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }
}
