// What `prompt-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl LanguageModel {
    /// `LanguageModel.measureContextUsage`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel.measureContextUsage`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "measureContextUsage", throws, promise)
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
        rydshift::host(method = "measureContextUsage", throws, promise)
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
    #[cfg_attr(rydshift, rydshift::host(getter = "contextUsage"))]
    pub fn context_usage(&self) -> f64 {
        match self.absent {}
    }

    /// `LanguageModel.contextWindow`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel.contextWindow`).
    #[cfg_attr(rydshift, rydshift::host(getter = "contextWindow"))]
    pub fn context_window(&self) -> f64 {
        match self.absent {}
    }

    /// `LanguageModel.oncontextoverflow`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel.contextoverflow_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "oncontextoverflow"))]
    pub fn oncontextoverflow(&self) -> JsValue {
        match self.absent {}
    }

    /// `LanguageModel.oncontextoverflow`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel.contextoverflow_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "oncontextoverflow"))]
    pub fn set_oncontextoverflow(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `LanguageModel.clone`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel.clone`).
    #[cfg_attr(rydshift, rydshift::host(method = "clone", throws, promise))]
    pub fn clone_language_model(&self) -> Promised<Result<LanguageModel, JsError>> {
        match self.absent {}
    }

    /// `LanguageModel.clone`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.LanguageModel.clone`).
    #[cfg_attr(rydshift, rydshift::host(method = "clone", throws, promise))]
    pub fn clone_with_options(
        &self,
        options: &LanguageModelCloneOptions,
    ) -> Promised<Result<LanguageModel, JsError>> {
        let _ = options;
        match self.absent {}
    }
}

/// The dictionary `LanguageModelCreateOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct LanguageModelCreateOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "topK"))]
    pub top_k: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "temperature"))]
    pub temperature: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "samplingMode"))]
    pub sampling_mode: Option<LanguageModelSamplingMode>,
    #[cfg_attr(rydshift, rydshift::host(member = "expectedInputs"))]
    pub expected_inputs: Option<Vec<LanguageModelExpected>>,
    #[cfg_attr(rydshift, rydshift::host(member = "expectedOutputs"))]
    pub expected_outputs: Option<Vec<LanguageModelExpected>>,
    #[cfg_attr(rydshift, rydshift::host(member = "tools"))]
    pub tools: Option<Vec<LanguageModelTool>>,
    #[cfg_attr(rydshift, rydshift::host(member = "signal"))]
    pub signal: Option<AbortSignal>,
    #[cfg_attr(rydshift, rydshift::host(member = "monitor"))]
    pub monitor: Option<JsFunction>,
    #[cfg_attr(rydshift, rydshift::host(member = "initialPrompts"))]
    pub initial_prompts: Option<Vec<LanguageModelMessage>>,
}

/// The dictionary `LanguageModelCreateCoreOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct LanguageModelCreateCoreOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "topK"))]
    pub top_k: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "temperature"))]
    pub temperature: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "samplingMode"))]
    pub sampling_mode: Option<LanguageModelSamplingMode>,
    #[cfg_attr(rydshift, rydshift::host(member = "expectedInputs"))]
    pub expected_inputs: Option<Vec<LanguageModelExpected>>,
    #[cfg_attr(rydshift, rydshift::host(member = "expectedOutputs"))]
    pub expected_outputs: Option<Vec<LanguageModelExpected>>,
    #[cfg_attr(rydshift, rydshift::host(member = "tools"))]
    pub tools: Option<Vec<LanguageModelTool>>,
}

/// The dictionary `LanguageModelMessage`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct LanguageModelMessage {
    #[cfg_attr(rydshift, rydshift::host(member = "role"))]
    pub role: LanguageModelMessageRole,
    #[cfg_attr(rydshift, rydshift::host(member = "content"))]
    pub content: StringOrLanguageModelMessageContentSequence,
    #[cfg_attr(rydshift, rydshift::host(member = "prefix"))]
    pub prefix: Option<bool>,
}

/// The dictionary `LanguageModelPromptOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct LanguageModelPromptOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "responseConstraint"))]
    pub response_constraint: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "omitResponseConstraintInput"))]
    pub omit_response_constraint_input: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "signal"))]
    pub signal: Option<AbortSignal>,
}

/// The dictionary `LanguageModelAppendOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct LanguageModelAppendOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "signal"))]
    pub signal: Option<AbortSignal>,
}

/// The dictionary `LanguageModelCloneOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct LanguageModelCloneOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "signal"))]
    pub signal: Option<AbortSignal>,
}

/// The enumeration `LanguageModelSamplingMode`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum LanguageModelSamplingMode {
    #[cfg_attr(rydshift, rydshift::host(value = "most-predictable"))]
    MostPredictable,
    #[cfg_attr(rydshift, rydshift::host(value = "predictable"))]
    Predictable,
    #[cfg_attr(rydshift, rydshift::host(value = "slightly-predictable"))]
    SlightlyPredictable,
    #[cfg_attr(rydshift, rydshift::host(value = "balanced"))]
    Balanced,
    #[cfg_attr(rydshift, rydshift::host(value = "slightly-creative"))]
    SlightlyCreative,
    #[cfg_attr(rydshift, rydshift::host(value = "creative"))]
    Creative,
    #[cfg_attr(rydshift, rydshift::host(value = "most-creative"))]
    MostCreative,
}

/// The dictionary `LanguageModelExpected`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct LanguageModelExpected {
    #[cfg_attr(rydshift, rydshift::host(member = "type"))]
    pub type_: LanguageModelMessageType,
    #[cfg_attr(rydshift, rydshift::host(member = "languages"))]
    pub languages: Option<Vec<String>>,
}

/// The dictionary `LanguageModelTool`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct LanguageModelTool {
    #[cfg_attr(rydshift, rydshift::host(member = "name"))]
    pub name: String,
    #[cfg_attr(rydshift, rydshift::host(member = "description"))]
    pub description: String,
    #[cfg_attr(rydshift, rydshift::host(member = "inputSchema"))]
    pub input_schema: JsValue,
    #[cfg_attr(rydshift, rydshift::host(member = "execute"))]
    pub execute: JsFunction,
}
