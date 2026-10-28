// What `speech-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SpeechRecognition {
    /// `SpeechRecognition.abort`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.abort`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "abort"))]
    pub fn abort(&self) {
        match self.absent {}
    }

    /// `SpeechRecognition.available`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.available_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "SpeechRecognition.available", throws, promise)
    )]
    pub fn available(
        scope: &Window,
        feature: crate::web::sys::features::SpeechRecognitionAvailable,
        options: &SpeechRecognitionOptions,
    ) -> Promised<Result<AvailabilityStatus, SpeechRecognitionAvailableError>> {
        let _ = (feature, options);
        match scope.absent {}
    }

    /// `SpeechRecognition.install`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.install_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "SpeechRecognition.install", throws, promise)
    )]
    pub fn install(
        scope: &Window,
        feature: crate::web::sys::features::SpeechRecognitionInstall,
        options: &SpeechRecognitionOptions,
    ) -> Promised<Result<bool, SpeechRecognitionInstallError>> {
        let _ = (feature, options);
        match scope.absent {}
    }

    /// `SpeechRecognition.onaudiostart`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.audiostart_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onaudiostart"))]
    pub fn onaudiostart(&self) -> JsValue {
        match self.absent {}
    }

    /// `SpeechRecognition.onaudiostart`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.audiostart_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onaudiostart"))]
    pub fn set_onaudiostart(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SpeechRecognition.onsoundstart`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.soundstart_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onsoundstart"))]
    pub fn onsoundstart(&self) -> JsValue {
        match self.absent {}
    }

    /// `SpeechRecognition.onsoundstart`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.soundstart_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onsoundstart"))]
    pub fn set_onsoundstart(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SpeechRecognition.onspeechstart`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.speechstart_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onspeechstart"))]
    pub fn onspeechstart(&self) -> JsValue {
        match self.absent {}
    }

    /// `SpeechRecognition.onspeechstart`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.speechstart_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onspeechstart"))]
    pub fn set_onspeechstart(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SpeechRecognition.onspeechend`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.speechend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onspeechend"))]
    pub fn onspeechend(&self) -> JsValue {
        match self.absent {}
    }
}

impl SpeechRecognition {
    /// `SpeechRecognition.onspeechend`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.speechend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onspeechend"))]
    pub fn set_onspeechend(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SpeechRecognition.onsoundend`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.soundend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onsoundend"))]
    pub fn onsoundend(&self) -> JsValue {
        match self.absent {}
    }

    /// `SpeechRecognition.onsoundend`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.soundend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onsoundend"))]
    pub fn set_onsoundend(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SpeechRecognition.onaudioend`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.audioend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onaudioend"))]
    pub fn onaudioend(&self) -> JsValue {
        match self.absent {}
    }

    /// `SpeechRecognition.onaudioend`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.audioend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onaudioend"))]
    pub fn set_onaudioend(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SpeechRecognition.onresult`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.result_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onresult"))]
    pub fn onresult(&self) -> JsValue {
        match self.absent {}
    }

    /// `SpeechRecognition.onresult`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.result_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onresult"))]
    pub fn set_onresult(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SpeechRecognition.onnomatch`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.nomatch_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onnomatch"))]
    pub fn onnomatch(&self) -> JsValue {
        match self.absent {}
    }

    /// `SpeechRecognition.onnomatch`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.nomatch_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onnomatch"))]
    pub fn set_onnomatch(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SpeechRecognition.onerror`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.SpeechRecognition.error_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onerror"))]
    pub fn onerror(&self) -> JsValue {
        match self.absent {}
    }
}
