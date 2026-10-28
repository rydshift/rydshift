// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `SanitizerElementWithAttributes` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum SanitizerElementWithAttributes {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
    SanitizerElementNamespaceWithAttributes(Box<SanitizerElementNamespaceWithAttributes>),
}

impl From<String> for SanitizerElementWithAttributes {
    fn from(value: String) -> Self {
        SanitizerElementWithAttributes::String(value)
    }
}

impl From<&str> for SanitizerElementWithAttributes {
    fn from(value: &str) -> Self {
        SanitizerElementWithAttributes::String(value.to_string())
    }
}

impl From<SanitizerElementNamespaceWithAttributes> for SanitizerElementWithAttributes {
    fn from(value: SanitizerElementNamespaceWithAttributes) -> Self {
        SanitizerElementWithAttributes::SanitizerElementNamespaceWithAttributes(Box::new(value))
    }
}

/// One of the platform's types the union `SanitizerElement` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum SanitizerElement {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
    SanitizerElementNamespace(Box<SanitizerElementNamespace>),
}

impl From<String> for SanitizerElement {
    fn from(value: String) -> Self {
        SanitizerElement::String(value)
    }
}

impl From<&str> for SanitizerElement {
    fn from(value: &str) -> Self {
        SanitizerElement::String(value.to_string())
    }
}

impl From<SanitizerElementNamespace> for SanitizerElement {
    fn from(value: SanitizerElementNamespace) -> Self {
        SanitizerElement::SanitizerElementNamespace(Box::new(value))
    }
}

/// One of the platform's types the union `SanitizerPi` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum SanitizerPi {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
    SanitizerProcessingInstruction(Box<SanitizerProcessingInstruction>),
}

impl From<String> for SanitizerPi {
    fn from(value: String) -> Self {
        SanitizerPi::String(value)
    }
}

impl From<&str> for SanitizerPi {
    fn from(value: &str) -> Self {
        SanitizerPi::String(value.to_string())
    }
}

impl From<SanitizerProcessingInstruction> for SanitizerPi {
    fn from(value: SanitizerProcessingInstruction) -> Self {
        SanitizerPi::SanitizerProcessingInstruction(Box::new(value))
    }
}

/// One of the platform's types the union `SanitizerAttribute` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum SanitizerAttribute {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
    SanitizerAttributeNamespace(Box<SanitizerAttributeNamespace>),
}

impl From<String> for SanitizerAttribute {
    fn from(value: String) -> Self {
        SanitizerAttribute::String(value)
    }
}

impl From<&str> for SanitizerAttribute {
    fn from(value: &str) -> Self {
        SanitizerAttribute::String(value.to_string())
    }
}

impl From<SanitizerAttributeNamespace> for SanitizerAttribute {
    fn from(value: SanitizerAttributeNamespace) -> Self {
        SanitizerAttribute::SanitizerAttributeNamespace(Box::new(value))
    }
}

/// One of the platform's types the union `UrnOrConfig` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum UrnOrConfig {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "FencedFrameConfig"))]
    FencedFrameConfig(FencedFrameConfig),
}

impl From<String> for UrnOrConfig {
    fn from(value: String) -> Self {
        UrnOrConfig::String(value)
    }
}

impl From<&str> for UrnOrConfig {
    fn from(value: &str) -> Self {
        UrnOrConfig::String(value.to_string())
    }
}

impl From<FencedFrameConfig> for UrnOrConfig {
    fn from(value: FencedFrameConfig) -> Self {
        UrnOrConfig::FencedFrameConfig(value)
    }
}

/// One of the platform's types the union `VibratePattern` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum VibratePattern {
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "number"))]
    UnsignedLong(u32),
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Array"))]
    UnsignedLongSequence(Vec<u32>),
}

impl From<u32> for VibratePattern {
    fn from(value: u32) -> Self {
        VibratePattern::UnsignedLong(value)
    }
}

impl From<Vec<u32>> for VibratePattern {
    fn from(value: Vec<u32>) -> Self {
        VibratePattern::UnsignedLongSequence(value)
    }
}

/// One of the platform's types the union `ImageDataArray` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum ImageDataArray {
    Uint8ClampedArray(JsValue),
    Float16Array(JsValue),
}

/// One of the platform's types the union `TrustedScriptUrlOrString` holds.
#[cfg_attr(rydshift, rydshift_tool::web(union))]
#[derive(Clone)]
pub enum TrustedScriptUrlOrString {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TrustedScriptURL"))]
    TrustedScriptUrl(TrustedScriptUrl),
    #[cfg_attr(rydshift, rydshift_tool::web(type_of = "string"))]
    String(String),
}

impl From<TrustedScriptUrl> for TrustedScriptUrlOrString {
    fn from(value: TrustedScriptUrl) -> Self {
        TrustedScriptUrlOrString::TrustedScriptUrl(value)
    }
}

impl From<String> for TrustedScriptUrlOrString {
    fn from(value: String) -> Self {
        TrustedScriptUrlOrString::String(value)
    }
}

impl From<&str> for TrustedScriptUrlOrString {
    fn from(value: &str) -> Self {
        TrustedScriptUrlOrString::String(value.to_string())
    }
}
