// What `prompt-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl LanguageModel {
    /// `LanguageModel.measureContextUsage`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel.measureContextUsage`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "measureContextUsage", throws, promise)
    )]
    pub fn measure_context_usage(
        &self,
        input: LanguageModelPrompt,
    ) -> Promised<Result<f64, JsError>> {
        let _ = input;
        match self.absent {}
    }

    /// `LanguageModel.measureContextUsage`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel.measureContextUsage`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "measureContextUsage", throws, promise)
    )]
    pub fn measure_context_usage_with_options(
        &self,
        input: LanguageModelPrompt,
        options: &LanguageModelPromptOptions,
    ) -> Promised<Result<f64, JsError>> {
        let _ = (input, options);
        match self.absent {}
    }

    /// `LanguageModel.contextUsage`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel.contextUsage`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "contextUsage"))]
    pub fn context_usage(&self) -> f64 {
        match self.absent {}
    }

    /// `LanguageModel.contextWindow`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel.contextWindow`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "contextWindow"))]
    pub fn context_window(&self) -> f64 {
        match self.absent {}
    }

    /// `LanguageModel.oncontextoverflow`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel.contextoverflow_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oncontextoverflow"))]
    pub fn oncontextoverflow(&self) -> JsValue {
        match self.absent {}
    }

    /// `LanguageModel.oncontextoverflow`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel.contextoverflow_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oncontextoverflow"))]
    pub fn set_oncontextoverflow(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `LanguageModel.clone`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel.clone`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clone", throws, promise))]
    pub fn clone_language_model(&self) -> Promised<Result<LanguageModel, JsError>> {
        match self.absent {}
    }

    /// `LanguageModel.clone`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel.clone`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clone", throws, promise))]
    pub fn clone_with_options(
        &self,
        options: &LanguageModelCloneOptions,
    ) -> Promised<Result<LanguageModel, JsError>> {
        let _ = options;
        match self.absent {}
    }
}

/// The dictionary `LanguageModelCreateOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct LanguageModelCreateOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "topK"))]
    pub top_k: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "temperature"))]
    pub temperature: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "samplingMode"))]
    pub sampling_mode: Option<LanguageModelSamplingMode>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "expectedInputs"))]
    pub expected_inputs: Option<Vec<LanguageModelExpected>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "expectedOutputs"))]
    pub expected_outputs: Option<Vec<LanguageModelExpected>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "tools"))]
    pub tools: Option<Vec<LanguageModelToolDeclaration>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "signal"))]
    pub signal: Option<AbortSignal>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "monitor"))]
    pub monitor: Option<JsFunction>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "initialPrompts"))]
    pub initial_prompts: Option<Vec<LanguageModelMessage>>,
}

/// The dictionary `LanguageModelCreateCoreOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct LanguageModelCreateCoreOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "topK"))]
    pub top_k: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "temperature"))]
    pub temperature: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "samplingMode"))]
    pub sampling_mode: Option<LanguageModelSamplingMode>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "expectedInputs"))]
    pub expected_inputs: Option<Vec<LanguageModelExpected>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "expectedOutputs"))]
    pub expected_outputs: Option<Vec<LanguageModelExpected>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "tools"))]
    pub tools: Option<Vec<LanguageModelToolDeclaration>>,
}

/// The dictionary `LanguageModelMessageContent`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct LanguageModelMessageContent {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "type"))]
    pub type_: LanguageModelMessageType,
}

/// The dictionary `LanguageModelMessage`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct LanguageModelMessage {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "role"))]
    pub role: LanguageModelMessageRole,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "content"))]
    pub content: StringOrLanguageModelMessageContentSequence,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "prefix"))]
    pub prefix: Option<bool>,
}

/// The dictionary `LanguageModelPromptOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct LanguageModelPromptOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "responseConstraint"))]
    pub response_constraint: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "omitResponseConstraintInput"))]
    pub omit_response_constraint_input: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "signal"))]
    pub signal: Option<AbortSignal>,
}

/// The dictionary `LanguageModelAppendOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct LanguageModelAppendOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "signal"))]
    pub signal: Option<AbortSignal>,
}

/// The dictionary `LanguageModelCloneOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct LanguageModelCloneOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "signal"))]
    pub signal: Option<AbortSignal>,
}

/// The enumeration `LanguageModelMessageType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LanguageModelMessageType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "text"))]
    Text,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "image"))]
    Image,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "audio"))]
    Audio,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "tool-call"))]
    ToolCall,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "tool-response"))]
    ToolResponse,
}

/// The enumeration `LanguageModelSamplingMode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LanguageModelSamplingMode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "most-predictable"))]
    MostPredictable,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "predictable"))]
    Predictable,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "slightly-predictable"))]
    SlightlyPredictable,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "balanced"))]
    Balanced,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "slightly-creative"))]
    SlightlyCreative,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "creative"))]
    Creative,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "most-creative"))]
    MostCreative,
}
