// What `speech-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `SpeechSynthesisUtterance`: [MDN](https://developer.mozilla.org/docs/Web/API/SpeechSynthesisUtterance).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SpeechSynthesisUtterance"))]
pub struct SpeechSynthesisUtterance {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for SpeechSynthesisUtterance {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for SpeechSynthesisUtterance {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SpeechSynthesisUtterance {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SpeechSynthesisUtterance {}

impl Handle for SpeechSynthesisUtterance {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SpeechSynthesisUtterance {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SpeechSynthesisUtterance"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SpeechSynthesisUtterance {
    /// `new SpeechSynthesisUtterance(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "SpeechSynthesisUtterance", throws)
    )]
    pub fn new(scope: &Window) -> Result<SpeechSynthesisUtterance, JsError> {
        match scope.absent {}
    }

    /// `new SpeechSynthesisUtterance(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "SpeechSynthesisUtterance", throws)
    )]
    pub fn new_with_text(scope: &Window, text: &str) -> Result<SpeechSynthesisUtterance, JsError> {
        let _ = text;
        match scope.absent {}
    }

    /// `SpeechSynthesisUtterance.text`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "text"))]
    pub fn text(&self) -> String {
        match self.absent {}
    }

    /// `SpeechSynthesisUtterance.text`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "text"))]
    pub fn set_text(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `SpeechSynthesisUtterance.lang`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lang"))]
    pub fn lang(&self) -> String {
        match self.absent {}
    }

    /// `SpeechSynthesisUtterance.lang`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "lang"))]
    pub fn set_lang(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `SpeechSynthesisUtterance.voice`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "voice"))]
    pub fn voice(&self) -> Option<SpeechSynthesisVoice> {
        match self.absent {}
    }

    /// `SpeechSynthesisUtterance.voice`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "voice"))]
    pub fn set_voice(&self, value: Option<&SpeechSynthesisVoice>) {
        let _ = value;
        match self.absent {}
    }

    /// `SpeechSynthesisUtterance.volume`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "volume"))]
    pub fn volume(&self) -> f32 {
        match self.absent {}
    }

    /// `SpeechSynthesisUtterance.volume`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "volume"))]
    pub fn set_volume(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }
}

impl SpeechSynthesisUtterance {
    /// `SpeechSynthesisUtterance.rate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rate"))]
    pub fn rate(&self) -> f32 {
        match self.absent {}
    }

    /// `SpeechSynthesisUtterance.rate`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "rate"))]
    pub fn set_rate(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SpeechSynthesisUtterance.pitch`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pitch"))]
    pub fn pitch(&self) -> f32 {
        match self.absent {}
    }

    /// `SpeechSynthesisUtterance.pitch`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "pitch"))]
    pub fn set_pitch(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SpeechSynthesisUtterance.onstart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onstart"))]
    pub fn onstart(&self) -> JsValue {
        match self.absent {}
    }

    /// `SpeechSynthesisUtterance.onstart`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onstart"))]
    pub fn set_onstart(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SpeechSynthesisUtterance.onend`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onend"))]
    pub fn onend(&self) -> JsValue {
        match self.absent {}
    }

    /// `SpeechSynthesisUtterance.onend`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onend"))]
    pub fn set_onend(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SpeechSynthesisUtterance.onerror`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onerror"))]
    pub fn onerror(&self) -> JsValue {
        match self.absent {}
    }

    /// `SpeechSynthesisUtterance.onerror`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onerror"))]
    pub fn set_onerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
