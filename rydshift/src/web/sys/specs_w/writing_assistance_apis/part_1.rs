// What `writing-assistance-apis` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Summarizer {
    /// `Summarizer.format`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Summarizer.format`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "format"))]
    pub fn format(&self) -> SummarizerFormat {
        match self.absent {}
    }

    /// `Summarizer.length`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Summarizer.length`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> SummarizerLength {
        match self.absent {}
    }

    /// `Summarizer.expectedInputLanguages`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Summarizer.expectedInputLanguages`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "expectedInputLanguages"))]
    pub fn expected_input_languages(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// `Summarizer.expectedContextLanguages`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Summarizer.expectedContextLanguages`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "expectedContextLanguages"))]
    pub fn expected_context_languages(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// `Summarizer.outputLanguage`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Summarizer.outputLanguage`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "outputLanguage"))]
    pub fn output_language(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Summarizer.measureInputUsage`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Summarizer.measureInputUsage`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "measureInputUsage", throws, promise)
    )]
    pub fn measure_input_usage(&self, input: &str) -> Promised<Result<f64, JsError>> {
        let _ = input;
        match self.absent {}
    }

    /// `Summarizer.measureInputUsage`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Summarizer.measureInputUsage`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "measureInputUsage", throws, promise)
    )]
    pub fn measure_input_usage_with_options(
        &self,
        input: &str,
        options: &SummarizerSummarizeOptions,
    ) -> Promised<Result<f64, JsError>> {
        let _ = (input, options);
        match self.absent {}
    }

    /// `Summarizer.inputQuota`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Summarizer.inputQuota`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "inputQuota"))]
    pub fn input_quota(&self) -> f64 {
        match self.absent {}
    }

    /// `Summarizer.destroy`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Summarizer.destroy`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "destroy"))]
    pub fn destroy(&self) {
        match self.absent {}
    }
}

/// `CreateMonitor`: [MDN](https://developer.mozilla.org/docs/Web/API/CreateMonitor).
/// Shipped by Blink, not by every engine (browser-compat-data `api.CreateMonitor`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CreateMonitor"))]
pub struct CreateMonitor {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for CreateMonitor {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for CreateMonitor {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CreateMonitor {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CreateMonitor {}

impl Handle for CreateMonitor {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CreateMonitor {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CreateMonitor"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CreateMonitor {
    /// `CreateMonitor.ondownloadprogress`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CreateMonitor.downloadprogress_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ondownloadprogress"))]
    pub fn ondownloadprogress(&self) -> JsValue {
        match self.absent {}
    }

    /// `CreateMonitor.ondownloadprogress`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CreateMonitor.downloadprogress_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ondownloadprogress"))]
    pub fn set_ondownloadprogress(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// The enumeration `Availability`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Availability {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "unavailable"))]
    Unavailable,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "downloadable"))]
    Downloadable,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "downloading"))]
    Downloading,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "available"))]
    Available,
}

/// The dictionary `SummarizerCreateOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct SummarizerCreateOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "type"))]
    pub type_: Option<SummarizerType>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "format"))]
    pub format: Option<SummarizerFormat>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "length"))]
    pub length: Option<SummarizerLength>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "preference"))]
    pub preference: Option<PerformancePreference>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "expectedInputLanguages"))]
    pub expected_input_languages: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "expectedContextLanguages"))]
    pub expected_context_languages: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "outputLanguage"))]
    pub output_language: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "signal"))]
    pub signal: Option<AbortSignal>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "monitor"))]
    pub monitor: Option<JsFunction>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sharedContext"))]
    pub shared_context: Option<String>,
}

/// The dictionary `SummarizerCreateCoreOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct SummarizerCreateCoreOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "type"))]
    pub type_: Option<SummarizerType>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "format"))]
    pub format: Option<SummarizerFormat>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "length"))]
    pub length: Option<SummarizerLength>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "preference"))]
    pub preference: Option<PerformancePreference>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "expectedInputLanguages"))]
    pub expected_input_languages: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "expectedContextLanguages"))]
    pub expected_context_languages: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "outputLanguage"))]
    pub output_language: Option<String>,
}
