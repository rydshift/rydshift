// What `translation-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `Translator`: [MDN](https://developer.mozilla.org/docs/Web/API/Translator).
/// Shipped by Blink, not by every engine (browser-compat-data `api.Translator`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Translator"))]
pub struct Translator {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Translator {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Translator {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Translator {}

impl Handle for Translator {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Translator {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Translator"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Translator {
    /// `Translator.create`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Translator.create_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "Translator.create", throws, promise)
    )]
    pub fn create(
        scope: &Window,
        feature: crate::web::sys::features::Translator,
        options: &TranslatorCreateOptions,
    ) -> Promised<Result<Translator, JsError>> {
        let _ = (feature, options);
        match scope.absent {}
    }

    /// `Translator.availability`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Translator.availability_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "Translator.availability", throws, promise)
    )]
    pub fn availability(
        scope: &Window,
        feature: crate::web::sys::features::Translator,
        options: &TranslatorCreateCoreOptions,
    ) -> Promised<Result<Availability, JsError>> {
        let _ = (feature, options);
        match scope.absent {}
    }

    /// `Translator.translate`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Translator.translate`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "translate", throws, promise))]
    pub fn translate(&self, input: &str) -> Promised<Result<String, JsError>> {
        let _ = input;
        match self.absent {}
    }

    /// `Translator.translate`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Translator.translate`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "translate", throws, promise))]
    pub fn translate_with_options(
        &self,
        input: &str,
        options: &TranslatorTranslateOptions,
    ) -> Promised<Result<String, JsError>> {
        let _ = (input, options);
        match self.absent {}
    }

    /// `Translator.translateStreaming`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Translator.translateStreaming`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "translateStreaming", throws))]
    pub fn translate_streaming(&self, input: &str) -> Result<ReadableStream, JsError> {
        let _ = input;
        match self.absent {}
    }

    /// `Translator.translateStreaming`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Translator.translateStreaming`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "translateStreaming", throws))]
    pub fn translate_streaming_with_options(
        &self,
        input: &str,
        options: &TranslatorTranslateOptions,
    ) -> Result<ReadableStream, JsError> {
        let _ = (input, options);
        match self.absent {}
    }

    /// `Translator.sourceLanguage`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Translator.sourceLanguage`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sourceLanguage"))]
    pub fn source_language(&self) -> String {
        match self.absent {}
    }

    /// `Translator.targetLanguage`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Translator.targetLanguage`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "targetLanguage"))]
    pub fn target_language(&self) -> String {
        match self.absent {}
    }

    /// `Translator.measureInputUsage`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Translator.measureInputUsage`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "measureInputUsage", throws, promise)
    )]
    pub fn measure_input_usage(&self, input: &str) -> Promised<Result<f64, JsError>> {
        let _ = input;
        match self.absent {}
    }

    /// `Translator.measureInputUsage`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Translator.measureInputUsage`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "measureInputUsage", throws, promise)
    )]
    pub fn measure_input_usage_with_options(
        &self,
        input: &str,
        options: &TranslatorTranslateOptions,
    ) -> Promised<Result<f64, JsError>> {
        let _ = (input, options);
        match self.absent {}
    }
}

impl Translator {
    /// `Translator.inputQuota`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Translator.inputQuota`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "inputQuota"))]
    pub fn input_quota(&self) -> f64 {
        match self.absent {}
    }
}

/// `LanguageDetector`: [MDN](https://developer.mozilla.org/docs/Web/API/LanguageDetector).
/// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageDetector`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "LanguageDetector"))]
pub struct LanguageDetector {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for LanguageDetector {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for LanguageDetector {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for LanguageDetector {}

impl Handle for LanguageDetector {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for LanguageDetector {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "LanguageDetector"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
