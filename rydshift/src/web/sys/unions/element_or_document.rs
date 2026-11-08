// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `ElementOrDocument` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum ElementOrDocument {
    Element(Element),
    Document(Document),
}

impl From<Element> for ElementOrDocument {
    fn from(value: Element) -> Self {
        ElementOrDocument::Element(value)
    }
}

impl From<Document> for ElementOrDocument {
    fn from(value: Document) -> Self {
        ElementOrDocument::Document(value)
    }
}

/// One of the platform's types the union `MediaStreamTrackAudioStatsOrMediaStreamTrackVideoStats` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum MediaStreamTrackAudioStatsOrMediaStreamTrackVideoStats {
    MediaStreamTrackAudioStats(MediaStreamTrackAudioStats),
    MediaStreamTrackVideoStats(MediaStreamTrackVideoStats),
}

impl From<MediaStreamTrackAudioStats> for MediaStreamTrackAudioStatsOrMediaStreamTrackVideoStats {
    fn from(value: MediaStreamTrackAudioStats) -> Self {
        MediaStreamTrackAudioStatsOrMediaStreamTrackVideoStats::MediaStreamTrackAudioStats(value)
    }
}

impl From<MediaStreamTrackVideoStats> for MediaStreamTrackAudioStatsOrMediaStreamTrackVideoStats {
    fn from(value: MediaStreamTrackVideoStats) -> Self {
        MediaStreamTrackAudioStatsOrMediaStreamTrackVideoStats::MediaStreamTrackVideoStats(value)
    }
}

/// One of the platform's types the union `ObserverUnion` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum ObserverUnion {
    ObservableSubscriptionCallback(JsFunction),
    SubscriptionObserver(Box<SubscriptionObserver>),
}

impl From<JsFunction> for ObserverUnion {
    fn from(value: JsFunction) -> Self {
        ObserverUnion::ObservableSubscriptionCallback(value)
    }
}

impl From<SubscriptionObserver> for ObserverUnion {
    fn from(value: SubscriptionObserver) -> Self {
        ObserverUnion::SubscriptionObserver(Box::new(value))
    }
}

/// One of the platform's types the union `ObservableInspectorUnion` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum ObservableInspectorUnion {
    ObservableSubscriptionCallback(JsFunction),
    ObservableInspector(Box<ObservableInspector>),
}

impl From<JsFunction> for ObservableInspectorUnion {
    fn from(value: JsFunction) -> Self {
        ObservableInspectorUnion::ObservableSubscriptionCallback(value)
    }
}

impl From<ObservableInspector> for ObservableInspectorUnion {
    fn from(value: ObservableInspector) -> Self {
        ObservableInspectorUnion::ObservableInspector(Box::new(value))
    }
}

/// One of the platform's types the union `RotationMatrixType` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum RotationMatrixType {
    Float32Array(JsValue),
    Float64Array(JsValue),
    DomMatrix(DomMatrix),
}

impl From<DomMatrix> for RotationMatrixType {
    fn from(value: DomMatrix) -> Self {
        RotationMatrixType::DomMatrix(value)
    }
}

/// One of the platform's types the union `LanguageModelPromptResult` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum LanguageModelPromptResult {
    String(String),
    LanguageModelMessageContentSequence(Vec<LanguageModelMessageContent>),
}

impl From<String> for LanguageModelPromptResult {
    fn from(value: String) -> Self {
        LanguageModelPromptResult::String(value)
    }
}

impl From<&str> for LanguageModelPromptResult {
    fn from(value: &str) -> Self {
        LanguageModelPromptResult::String(value.to_string())
    }
}

impl From<Vec<LanguageModelMessageContent>> for LanguageModelPromptResult {
    fn from(value: Vec<LanguageModelMessageContent>) -> Self {
        LanguageModelPromptResult::LanguageModelMessageContentSequence(value)
    }
}

/// One of the platform's types the union `LanguageModelPrompt` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum LanguageModelPrompt {
    LanguageModelMessageSequence(Vec<LanguageModelMessage>),
    String(String),
}

impl From<Vec<LanguageModelMessage>> for LanguageModelPrompt {
    fn from(value: Vec<LanguageModelMessage>) -> Self {
        LanguageModelPrompt::LanguageModelMessageSequence(value)
    }
}

impl From<String> for LanguageModelPrompt {
    fn from(value: String) -> Self {
        LanguageModelPrompt::String(value)
    }
}

impl From<&str> for LanguageModelPrompt {
    fn from(value: &str) -> Self {
        LanguageModelPrompt::String(value.to_string())
    }
}

/// One of the platform's types the union `BlobOrMediaSource` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum BlobOrMediaSource {
    Blob(Blob),
    MediaSource(MediaSource),
}

impl From<Blob> for BlobOrMediaSource {
    fn from(value: Blob) -> Self {
        BlobOrMediaSource::Blob(value)
    }
}

impl From<MediaSource> for BlobOrMediaSource {
    fn from(value: MediaSource) -> Self {
        BlobOrMediaSource::MediaSource(value)
    }
}

/// One of the platform's types the union `RouterRuleOrRouterRuleSequence` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum RouterRuleOrRouterRuleSequence {
    RouterRule(Box<RouterRule>),
    RouterRuleSequence(Vec<RouterRule>),
}

impl From<RouterRule> for RouterRuleOrRouterRuleSequence {
    fn from(value: RouterRule) -> Self {
        RouterRuleOrRouterRuleSequence::RouterRule(Box::new(value))
    }
}

impl From<Vec<RouterRule>> for RouterRuleOrRouterRuleSequence {
    fn from(value: Vec<RouterRule>) -> Self {
        RouterRuleOrRouterRuleSequence::RouterRuleSequence(value)
    }
}
