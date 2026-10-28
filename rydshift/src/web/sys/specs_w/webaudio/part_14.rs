// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl ChannelSplitterNode {
    /// `new ChannelSplitterNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "ChannelSplitterNode", throws)
    )]
    pub fn new(scope: &Window, context: &BaseAudioContext) -> Result<ChannelSplitterNode, JsError> {
        let _ = context;
        match scope.absent {}
    }

    /// `new ChannelSplitterNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "ChannelSplitterNode", throws)
    )]
    pub fn new_with_options(
        scope: &Window,
        context: &BaseAudioContext,
        options: &ChannelSplitterOptions,
    ) -> Result<ChannelSplitterNode, JsError> {
        let _ = (context, options);
        match scope.absent {}
    }
}

/// `ConstantSourceNode`: [MDN](https://developer.mozilla.org/docs/Web/API/ConstantSourceNode).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ConstantSourceNode"))]
pub struct ConstantSourceNode {
    pub(in crate::web::sys) parent: AudioScheduledSourceNode,
}

impl std::ops::Deref for ConstantSourceNode {
    type Target = AudioScheduledSourceNode;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &AudioScheduledSourceNode {
        &self.parent
    }
}

impl Clone for ConstantSourceNode {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ConstantSourceNode {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ConstantSourceNode {}

impl Handle for ConstantSourceNode {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ConstantSourceNode {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ConstantSourceNode"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ConstantSourceNode {
    /// `new ConstantSourceNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "ConstantSourceNode", throws)
    )]
    pub fn new(scope: &Window, context: &BaseAudioContext) -> Result<ConstantSourceNode, JsError> {
        let _ = context;
        match scope.absent {}
    }

    /// `new ConstantSourceNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "ConstantSourceNode", throws)
    )]
    pub fn new_with_options(
        scope: &Window,
        context: &BaseAudioContext,
        options: &ConstantSourceOptions,
    ) -> Result<ConstantSourceNode, JsError> {
        let _ = (context, options);
        match scope.absent {}
    }

    /// `ConstantSourceNode.offset`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "offset"))]
    pub fn offset(&self) -> AudioParam {
        match self.absent {}
    }
}

/// `ConvolverNode`: [MDN](https://developer.mozilla.org/docs/Web/API/ConvolverNode).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ConvolverNode"))]
pub struct ConvolverNode {
    pub(in crate::web::sys) parent: AudioNode,
}

impl std::ops::Deref for ConvolverNode {
    type Target = AudioNode;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &AudioNode {
        &self.parent
    }
}

impl Clone for ConvolverNode {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ConvolverNode {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ConvolverNode {}

impl Handle for ConvolverNode {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ConvolverNode {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ConvolverNode"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ConvolverNode {
    /// `new ConvolverNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "ConvolverNode"))]
    pub fn new(scope: &Window, context: &BaseAudioContext) -> ConvolverNode {
        let _ = context;
        match scope.absent {}
    }

    /// `new ConvolverNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "ConvolverNode"))]
    pub fn new_with_options(
        scope: &Window,
        context: &BaseAudioContext,
        options: &ConvolverOptions,
    ) -> ConvolverNode {
        let _ = (context, options);
        match scope.absent {}
    }

    /// `ConvolverNode.buffer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "buffer"))]
    pub fn buffer(&self) -> Option<AudioBuffer> {
        match self.absent {}
    }

    /// `ConvolverNode.buffer`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "buffer"))]
    pub fn set_buffer(&self, value: Option<&AudioBuffer>) {
        let _ = value;
        match self.absent {}
    }

    /// `ConvolverNode.normalize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "normalize"))]
    pub fn normalize(&self) -> bool {
        match self.absent {}
    }

    /// `ConvolverNode.normalize`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "normalize"))]
    pub fn set_normalize(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
