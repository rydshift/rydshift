// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `RouterRuleOrRouterRuleSequence` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum RouterRuleOrRouterRuleSequence {
    RouterRule(Box<RouterRule>),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Array"))]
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

/// One of the platform's types the union `ClientOrServiceWorkerOrMessagePort` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum ClientOrServiceWorkerOrMessagePort {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Client"))]
    Client(Client),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ServiceWorker"))]
    ServiceWorker(ServiceWorker),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MessagePort"))]
    MessagePort(MessagePort),
}

impl From<Client> for ClientOrServiceWorkerOrMessagePort {
    fn from(value: Client) -> Self {
        ClientOrServiceWorkerOrMessagePort::Client(value)
    }
}

impl From<ServiceWorker> for ClientOrServiceWorkerOrMessagePort {
    fn from(value: ServiceWorker) -> Self {
        ClientOrServiceWorkerOrMessagePort::ServiceWorker(value)
    }
}

impl From<MessagePort> for ClientOrServiceWorkerOrMessagePort {
    fn from(value: MessagePort) -> Self {
        ClientOrServiceWorkerOrMessagePort::MessagePort(value)
    }
}

/// One of the platform's types the union `ReadableStreamReader` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum ReadableStreamReader {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "ReadableStreamDefaultReader")
    )]
    ReadableStreamDefaultReader(ReadableStreamDefaultReader),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ReadableStreamBYOBReader"))]
    ReadableStreamByobReader(ReadableStreamByobReader),
}

impl From<ReadableStreamDefaultReader> for ReadableStreamReader {
    fn from(value: ReadableStreamDefaultReader) -> Self {
        ReadableStreamReader::ReadableStreamDefaultReader(value)
    }
}

impl From<ReadableStreamByobReader> for ReadableStreamReader {
    fn from(value: ReadableStreamByobReader) -> Self {
        ReadableStreamReader::ReadableStreamByobReader(value)
    }
}

/// One of the platform's types the union `StringSequenceSequenceOrStringRecordOrString` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum StringSequenceSequenceOrStringRecordOrString {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Array"))]
    StringSequenceSequence(Vec<Vec<String>>),
    StringRecord(Vec<(String, String)>),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
}

impl From<Vec<Vec<String>>> for StringSequenceSequenceOrStringRecordOrString {
    fn from(value: Vec<Vec<String>>) -> Self {
        StringSequenceSequenceOrStringRecordOrString::StringSequenceSequence(value)
    }
}

impl From<Vec<(String, String)>> for StringSequenceSequenceOrStringRecordOrString {
    fn from(value: Vec<(String, String)>) -> Self {
        StringSequenceSequenceOrStringRecordOrString::StringRecord(value)
    }
}

impl From<String> for StringSequenceSequenceOrStringRecordOrString {
    fn from(value: String) -> Self {
        StringSequenceSequenceOrStringRecordOrString::String(value)
    }
}

impl From<&str> for StringSequenceSequenceOrStringRecordOrString {
    fn from(value: &str) -> Self {
        StringSequenceSequenceOrStringRecordOrString::String(value.to_string())
    }
}

/// One of the platform's types the union `UrlPatternInput` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum UrlPatternInput {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
    UrlPatternInit(Box<UrlPatternInit>),
}

impl From<String> for UrlPatternInput {
    fn from(value: String) -> Self {
        UrlPatternInput::String(value)
    }
}

impl From<&str> for UrlPatternInput {
    fn from(value: &str) -> Self {
        UrlPatternInput::String(value.to_string())
    }
}

impl From<UrlPatternInit> for UrlPatternInput {
    fn from(value: UrlPatternInit) -> Self {
        UrlPatternInput::UrlPatternInit(Box::new(value))
    }
}

/// One of the platform's types the union `UnrestrictedDoubleOrKeyframeEffectOptions` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum UnrestrictedDoubleOrKeyframeEffectOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "number"))]
    UnrestrictedDouble(f64),
    KeyframeEffectOptions(Box<KeyframeEffectOptions>),
}

impl From<f64> for UnrestrictedDoubleOrKeyframeEffectOptions {
    fn from(value: f64) -> Self {
        UnrestrictedDoubleOrKeyframeEffectOptions::UnrestrictedDouble(value)
    }
}

impl From<KeyframeEffectOptions> for UnrestrictedDoubleOrKeyframeEffectOptions {
    fn from(value: KeyframeEffectOptions) -> Self {
        UnrestrictedDoubleOrKeyframeEffectOptions::KeyframeEffectOptions(Box::new(value))
    }
}

/// One of the platform's types the union `NdefMessageSource` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum NdefMessageSource {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
    BufferSource(Vec<u8>),
    NdefMessageInit(Box<NdefMessageInit>),
}

impl From<String> for NdefMessageSource {
    fn from(value: String) -> Self {
        NdefMessageSource::String(value)
    }
}

impl From<&str> for NdefMessageSource {
    fn from(value: &str) -> Self {
        NdefMessageSource::String(value.to_string())
    }
}

impl From<Vec<u8>> for NdefMessageSource {
    fn from(value: Vec<u8>) -> Self {
        NdefMessageSource::BufferSource(value)
    }
}

impl From<NdefMessageInit> for NdefMessageSource {
    fn from(value: NdefMessageInit) -> Self {
        NdefMessageSource::NdefMessageInit(Box::new(value))
    }
}
