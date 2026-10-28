// What `encoding` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `TextDecoderStream`: [MDN](https://developer.mozilla.org/docs/Web/API/TextDecoderStream).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "TextDecoderStream"))]
pub struct TextDecoderStream {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for TextDecoderStream {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TextDecoderStream {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TextDecoderStream {}

impl Handle for TextDecoderStream {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TextDecoderStream {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TextDecoderStream"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TextDecoderStream {
    /// `new TextDecoderStream(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "TextDecoderStream", throws)
    )]
    pub fn new(scope: &Global) -> Result<TextDecoderStream, JsError> {
        match scope.absent {}
    }

    /// `new TextDecoderStream(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "TextDecoderStream", throws)
    )]
    pub fn new_with_label(scope: &Global, label: &str) -> Result<TextDecoderStream, JsError> {
        let _ = label;
        match scope.absent {}
    }

    /// `new TextDecoderStream(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "TextDecoderStream", throws)
    )]
    pub fn new_with_label_and_options(
        scope: &Global,
        label: &str,
        options: &TextDecoderOptions,
    ) -> Result<TextDecoderStream, JsError> {
        let _ = (label, options);
        match scope.absent {}
    }

    /// `TextDecoderStream.encoding`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "encoding"))]
    pub fn encoding(&self) -> String {
        match self.absent {}
    }

    /// `TextDecoderStream.fatal`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fatal"))]
    pub fn fatal(&self) -> bool {
        match self.absent {}
    }

    /// `TextDecoderStream.ignoreBOM`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ignoreBOM"))]
    pub fn ignore_bom(&self) -> bool {
        match self.absent {}
    }
}

/// `TextEncoderStream`: [MDN](https://developer.mozilla.org/docs/Web/API/TextEncoderStream).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "TextEncoderStream"))]
pub struct TextEncoderStream {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for TextEncoderStream {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TextEncoderStream {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TextEncoderStream {}

impl Handle for TextEncoderStream {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TextEncoderStream {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TextEncoderStream"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TextEncoderStream {
    /// `new TextEncoderStream(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "TextEncoderStream", throws)
    )]
    pub fn new(scope: &Global) -> Result<TextEncoderStream, JsError> {
        match scope.absent {}
    }

    /// `TextEncoderStream.encoding`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "encoding"))]
    pub fn encoding(&self) -> String {
        match self.absent {}
    }
}

/// The dictionary `TextDecoderOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct TextDecoderOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "fatal"))]
    pub fatal: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "ignoreBOM"))]
    pub ignore_bom: Option<bool>,
}

/// The dictionary `TextDecodeOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct TextDecodeOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "stream"))]
    pub stream: Option<bool>,
}

/// The dictionary `TextEncoderEncodeIntoResult`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct TextEncoderEncodeIntoResult {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "read"))]
    pub read: Option<u64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "written"))]
    pub written: Option<u64>,
}
