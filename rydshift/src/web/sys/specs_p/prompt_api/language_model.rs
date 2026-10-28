// What `prompt-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `LanguageModel`: [MDN](https://developer.mozilla.org/docs/Web/API/LanguageModel).
/// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "LanguageModel"))]
pub struct LanguageModel {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for LanguageModel {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for LanguageModel {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for LanguageModel {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for LanguageModel {}

impl Handle for LanguageModel {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for LanguageModel {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "LanguageModel"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl LanguageModel {
    /// `LanguageModel.create`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel.create_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "LanguageModel.create", throws, promise)
    )]
    pub fn create(
        scope: &Window,
        feature: crate::web::sys::features::LanguageModel,
    ) -> Promised<Result<LanguageModel, JsError>> {
        let _ = feature;
        match scope.absent {}
    }

    /// `LanguageModel.create`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel.create_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "LanguageModel.create", throws, promise)
    )]
    pub fn create_with_options(
        scope: &Window,
        feature: crate::web::sys::features::LanguageModel,
        options: &LanguageModelCreateOptions,
    ) -> Promised<Result<LanguageModel, JsError>> {
        let _ = (feature, options);
        match scope.absent {}
    }

    /// `LanguageModel.availability`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel.availability_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "LanguageModel.availability", throws, promise)
    )]
    pub fn availability(
        scope: &Window,
        feature: crate::web::sys::features::LanguageModel,
    ) -> Promised<Result<Availability, JsError>> {
        let _ = feature;
        match scope.absent {}
    }

    /// `LanguageModel.availability`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel.availability_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "LanguageModel.availability", throws, promise)
    )]
    pub fn availability_with_options(
        scope: &Window,
        feature: crate::web::sys::features::LanguageModel,
        options: &LanguageModelCreateCoreOptions,
    ) -> Promised<Result<Availability, JsError>> {
        let _ = (feature, options);
        match scope.absent {}
    }

    /// `LanguageModel.prompt`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel.prompt`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "prompt", throws, promise))]
    pub fn prompt(
        &self,
        input: LanguageModelPrompt,
    ) -> Promised<Result<LanguageModelPromptResult, JsError>> {
        let _ = input;
        match self.absent {}
    }

    /// `LanguageModel.prompt`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel.prompt`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "prompt", throws, promise))]
    pub fn prompt_with_options(
        &self,
        input: LanguageModelPrompt,
        options: &LanguageModelPromptOptions,
    ) -> Promised<Result<LanguageModelPromptResult, JsError>> {
        let _ = (input, options);
        match self.absent {}
    }

    /// `LanguageModel.promptStreaming`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel.promptStreaming`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "promptStreaming", throws))]
    pub fn prompt_streaming(&self, input: LanguageModelPrompt) -> Result<ReadableStream, JsError> {
        let _ = input;
        match self.absent {}
    }

    /// `LanguageModel.promptStreaming`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel.promptStreaming`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "promptStreaming", throws))]
    pub fn prompt_streaming_with_options(
        &self,
        input: LanguageModelPrompt,
        options: &LanguageModelPromptOptions,
    ) -> Result<ReadableStream, JsError> {
        let _ = (input, options);
        match self.absent {}
    }

    /// `LanguageModel.append`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel.append`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "append", throws, promise))]
    pub fn append(&self, input: LanguageModelPrompt) -> Promised<Result<(), JsError>> {
        let _ = input;
        match self.absent {}
    }

    /// `LanguageModel.append`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel.append`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "append", throws, promise))]
    pub fn append_with_options(
        &self,
        input: LanguageModelPrompt,
        options: &LanguageModelAppendOptions,
    ) -> Promised<Result<(), JsError>> {
        let _ = (input, options);
        match self.absent {}
    }
}
