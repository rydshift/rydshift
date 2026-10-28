// What `translation-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl LanguageDetector {
    /// `LanguageDetector.create`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageDetector.create_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "LanguageDetector.create", throws, promise)
    )]
    pub fn create(
        scope: &Window,
        feature: crate::web::sys::features::LanguageDetector,
    ) -> Promised<Result<LanguageDetector, JsError>> {
        let _ = feature;
        match scope.absent {}
    }

    /// `LanguageDetector.create`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageDetector.create_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "LanguageDetector.create", throws, promise)
    )]
    pub fn create_with_options(
        scope: &Window,
        feature: crate::web::sys::features::LanguageDetector,
        options: &LanguageDetectorCreateOptions,
    ) -> Promised<Result<LanguageDetector, JsError>> {
        let _ = (feature, options);
        match scope.absent {}
    }

    /// `LanguageDetector.availability`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageDetector.availability_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "LanguageDetector.availability", throws, promise)
    )]
    pub fn availability(
        scope: &Window,
        feature: crate::web::sys::features::LanguageDetector,
    ) -> Promised<Result<Availability, JsError>> {
        let _ = feature;
        match scope.absent {}
    }

    /// `LanguageDetector.availability`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageDetector.availability_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "LanguageDetector.availability", throws, promise)
    )]
    pub fn availability_with_options(
        scope: &Window,
        feature: crate::web::sys::features::LanguageDetector,
        options: &LanguageDetectorCreateCoreOptions,
    ) -> Promised<Result<Availability, JsError>> {
        let _ = (feature, options);
        match scope.absent {}
    }

    /// `LanguageDetector.detect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageDetector.detect`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "detect", throws, promise))]
    pub fn detect(&self, input: &str) -> Promised<Result<Vec<LanguageDetectionResult>, JsError>> {
        let _ = input;
        match self.absent {}
    }

    /// `LanguageDetector.detect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageDetector.detect`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "detect", throws, promise))]
    pub fn detect_with_options(
        &self,
        input: &str,
        options: &LanguageDetectorDetectOptions,
    ) -> Promised<Result<Vec<LanguageDetectionResult>, JsError>> {
        let _ = (input, options);
        match self.absent {}
    }

    /// `LanguageDetector.expectedInputLanguages`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageDetector.expectedInputLanguages`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "expectedInputLanguages"))]
    pub fn expected_input_languages(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// `LanguageDetector.measureInputUsage`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageDetector.measureInputUsage`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "measureInputUsage", throws, promise)
    )]
    pub fn measure_input_usage(&self, input: &str) -> Promised<Result<f64, JsError>> {
        let _ = input;
        match self.absent {}
    }

    /// `LanguageDetector.measureInputUsage`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageDetector.measureInputUsage`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "measureInputUsage", throws, promise)
    )]
    pub fn measure_input_usage_with_options(
        &self,
        input: &str,
        options: &LanguageDetectorDetectOptions,
    ) -> Promised<Result<f64, JsError>> {
        let _ = (input, options);
        match self.absent {}
    }

    /// `LanguageDetector.inputQuota`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageDetector.inputQuota`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "inputQuota"))]
    pub fn input_quota(&self) -> f64 {
        match self.absent {}
    }
}

/// The dictionary `TranslatorCreateOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct TranslatorCreateOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sourceLanguage"))]
    pub source_language: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "targetLanguage"))]
    pub target_language: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "signal"))]
    pub signal: Option<AbortSignal>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "monitor"))]
    pub monitor: Option<JsFunction>,
}

/// The dictionary `TranslatorCreateCoreOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct TranslatorCreateCoreOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sourceLanguage"))]
    pub source_language: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "targetLanguage"))]
    pub target_language: String,
}

/// The dictionary `TranslatorTranslateOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct TranslatorTranslateOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "signal"))]
    pub signal: Option<AbortSignal>,
}

/// The dictionary `LanguageDetectorCreateOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct LanguageDetectorCreateOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "expectedInputLanguages"))]
    pub expected_input_languages: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "signal"))]
    pub signal: Option<AbortSignal>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "monitor"))]
    pub monitor: Option<JsFunction>,
}

/// The dictionary `LanguageDetectorCreateCoreOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct LanguageDetectorCreateCoreOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "expectedInputLanguages"))]
    pub expected_input_languages: Option<Vec<String>>,
}

/// The dictionary `LanguageDetectionResult`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct LanguageDetectionResult {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "detectedLanguage"))]
    pub detected_language: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "confidence"))]
    pub confidence: Option<f64>,
}

/// The dictionary `LanguageDetectorDetectOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct LanguageDetectorDetectOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "signal"))]
    pub signal: Option<AbortSignal>,
}
