// What `encoding` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `TextDecoder`: [MDN](https://developer.mozilla.org/docs/Web/API/TextDecoder).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "TextDecoder"))]
pub struct TextDecoder {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for TextDecoder {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TextDecoder {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TextDecoder {}

impl Handle for TextDecoder {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TextDecoder {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TextDecoder"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TextDecoder {
    /// `new TextDecoder(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "TextDecoder", throws))]
    pub fn new(scope: &Global) -> Result<TextDecoder, RangeError> {
        match scope.absent {}
    }

    /// `new TextDecoder(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "TextDecoder", throws))]
    pub fn new_with_label(scope: &Global, label: &str) -> Result<TextDecoder, RangeError> {
        let _ = label;
        match scope.absent {}
    }

    /// `new TextDecoder(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "TextDecoder", throws))]
    pub fn new_with_label_and_options(
        scope: &Global,
        label: &str,
        options: &TextDecoderOptions,
    ) -> Result<TextDecoder, RangeError> {
        let _ = (label, options);
        match scope.absent {}
    }

    /// `TextDecoder.decode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "decode", throws))]
    pub fn decode(&self) -> Result<String, TypeError> {
        match self.absent {}
    }

    /// `TextDecoder.decode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "decode", throws))]
    pub fn decode_with_input(&self, input: &[u8]) -> Result<String, TypeError> {
        let _ = input;
        match self.absent {}
    }

    /// `TextDecoder.decode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "decode", throws))]
    pub fn decode_with_input_and_options(
        &self,
        input: &[u8],
        options: &TextDecodeOptions,
    ) -> Result<String, TypeError> {
        let _ = (input, options);
        match self.absent {}
    }

    /// `TextDecoder.encoding`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "encoding"))]
    pub fn encoding(&self) -> String {
        match self.absent {}
    }

    /// `TextDecoder.fatal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fatal"))]
    pub fn fatal(&self) -> bool {
        match self.absent {}
    }

    /// `TextDecoder.ignoreBOM`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ignoreBOM"))]
    pub fn ignore_bom(&self) -> bool {
        match self.absent {}
    }
}

/// `TextEncoder`: [MDN](https://developer.mozilla.org/docs/Web/API/TextEncoder).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "TextEncoder"))]
pub struct TextEncoder {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for TextEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TextEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TextEncoder {}

impl Handle for TextEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TextEncoder {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TextEncoder"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TextEncoder {
    /// `new TextEncoder(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "TextEncoder", throws))]
    pub fn new(scope: &Global) -> Result<TextEncoder, JsError> {
        match scope.absent {}
    }

    /// `TextEncoder.encode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "encode"))]
    pub fn encode(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `TextEncoder.encode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "encode"))]
    pub fn encode_with_input(&self, input: &str) -> Vec<u8> {
        let _ = input;
        match self.absent {}
    }

    /// `TextEncoder.encodeInto`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "encodeInto"))]
    pub fn encode_into(&self, source: &str, destination: &[u8]) -> TextEncoderEncodeIntoResult {
        let _ = (source, destination);
        match self.absent {}
    }

    /// `TextEncoder.encoding`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "encoding"))]
    pub fn encoding(&self) -> String {
        match self.absent {}
    }
}
