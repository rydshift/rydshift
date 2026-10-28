// What `speech-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SpeechRecognition {
    /// `SpeechRecognition.unspokenPunctuation`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.unspokenPunctuation`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "unspokenPunctuation"))]
    pub fn set_unspoken_punctuation(
        &self,
        feature: crate::web::sys::features::SpeechRecognitionUnspokenPunctuation,
        value: bool,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SpeechRecognition.maxAlternatives`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.maxAlternatives`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxAlternatives"))]
    pub fn max_alternatives(&self) -> u32 {
        match self.absent {}
    }

    /// `SpeechRecognition.maxAlternatives`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.maxAlternatives`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "maxAlternatives"))]
    pub fn set_max_alternatives(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `SpeechRecognition.processLocally`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.processLocally`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "processLocally"))]
    pub fn process_locally(
        &self,
        feature: crate::web::sys::features::SpeechRecognitionProcessLocally,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `SpeechRecognition.processLocally`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.processLocally`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "processLocally"))]
    pub fn set_process_locally(
        &self,
        feature: crate::web::sys::features::SpeechRecognitionProcessLocally,
        value: bool,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SpeechRecognition.phrases`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.phrases`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "phrases"))]
    pub fn phrases(
        &self,
        feature: crate::web::sys::features::SpeechRecognitionPhrases,
    ) -> Vec<SpeechRecognitionPhrase> {
        let _ = feature;
        match self.absent {}
    }

    /// `SpeechRecognition.phrases`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.phrases`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "phrases"))]
    pub fn set_phrases(
        &self,
        feature: crate::web::sys::features::SpeechRecognitionPhrases,
        value: &[SpeechRecognitionPhrase],
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SpeechRecognition.start`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.start`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "start", throws))]
    pub fn start(&self) -> Result<(), InvalidStateError> {
        match self.absent {}
    }

    /// `SpeechRecognition.start`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.start`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "start", throws))]
    pub fn start_with_media_stream_track(
        &self,
        audio_track: &MediaStreamTrack,
    ) -> Result<(), InvalidStateError> {
        let _ = audio_track;
        match self.absent {}
    }

    /// `SpeechRecognition.stop`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.stop`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "stop"))]
    pub fn stop(&self) {
        match self.absent {}
    }
}
