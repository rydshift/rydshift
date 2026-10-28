// What `writing-assistance-apis` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl LanguageModel {
    /// `LanguageModel.destroy`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel.destroy`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "destroy"))]
    pub fn destroy(&self) {
        match self.absent {}
    }
}

impl Translator {
    /// `Translator.destroy`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Translator.destroy`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "destroy"))]
    pub fn destroy(&self) {
        match self.absent {}
    }
}

impl LanguageDetector {
    /// `LanguageDetector.destroy`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageDetector.destroy`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "destroy"))]
    pub fn destroy(&self) {
        match self.absent {}
    }
}

/// `Summarizer`: [MDN](https://developer.mozilla.org/docs/Web/API/Summarizer).
/// Shipped by Blink, not by every engine (browser-compat-data `api.Summarizer`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Summarizer"))]
pub struct Summarizer {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Summarizer {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Summarizer {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Summarizer {}

impl Handle for Summarizer {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Summarizer {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Summarizer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Summarizer {
    /// `Summarizer.create`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Summarizer.create_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "Summarizer.create", throws, promise)
    )]
    pub fn create(
        scope: &Window,
        feature: crate::web::sys::features::Summarizer,
    ) -> Promised<Result<Summarizer, JsError>> {
        let _ = feature;
        match scope.absent {}
    }

    /// `Summarizer.create`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Summarizer.create_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "Summarizer.create", throws, promise)
    )]
    pub fn create_with_options(
        scope: &Window,
        feature: crate::web::sys::features::Summarizer,
        options: &SummarizerCreateOptions,
    ) -> Promised<Result<Summarizer, JsError>> {
        let _ = (feature, options);
        match scope.absent {}
    }

    /// `Summarizer.availability`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Summarizer.availability_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "Summarizer.availability", throws, promise)
    )]
    pub fn availability(
        scope: &Window,
        feature: crate::web::sys::features::Summarizer,
    ) -> Promised<Result<Availability, JsError>> {
        let _ = feature;
        match scope.absent {}
    }

    /// `Summarizer.availability`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Summarizer.availability_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "Summarizer.availability", throws, promise)
    )]
    pub fn availability_with_options(
        scope: &Window,
        feature: crate::web::sys::features::Summarizer,
        options: &SummarizerCreateCoreOptions,
    ) -> Promised<Result<Availability, JsError>> {
        let _ = (feature, options);
        match scope.absent {}
    }

    /// `Summarizer.summarize`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Summarizer.summarize`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "summarize", throws, promise))]
    pub fn summarize(&self, input: &str) -> Promised<Result<String, JsError>> {
        let _ = input;
        match self.absent {}
    }

    /// `Summarizer.summarize`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Summarizer.summarize`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "summarize", throws, promise))]
    pub fn summarize_with_options(
        &self,
        input: &str,
        options: &SummarizerSummarizeOptions,
    ) -> Promised<Result<String, JsError>> {
        let _ = (input, options);
        match self.absent {}
    }

    /// `Summarizer.summarizeStreaming`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Summarizer.summarizeStreaming`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "summarizeStreaming", throws))]
    pub fn summarize_streaming(&self, input: &str) -> Result<ReadableStream, JsError> {
        let _ = input;
        match self.absent {}
    }

    /// `Summarizer.summarizeStreaming`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Summarizer.summarizeStreaming`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "summarizeStreaming", throws))]
    pub fn summarize_streaming_with_options(
        &self,
        input: &str,
        options: &SummarizerSummarizeOptions,
    ) -> Result<ReadableStream, JsError> {
        let _ = (input, options);
        match self.absent {}
    }

    /// `Summarizer.sharedContext`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Summarizer.sharedContext`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sharedContext"))]
    pub fn shared_context(&self) -> String {
        match self.absent {}
    }

    /// `Summarizer.type`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Summarizer.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> SummarizerType {
        match self.absent {}
    }
}
