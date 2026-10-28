// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `DelayNode`: [MDN](https://developer.mozilla.org/docs/Web/API/DelayNode).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "DelayNode"))]
pub struct DelayNode {
    pub(in crate::web::sys) parent: AudioNode,
}

impl std::ops::Deref for DelayNode {
    type Target = AudioNode;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &AudioNode {
        &self.parent
    }
}

impl Clone for DelayNode {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DelayNode {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DelayNode {}

impl Handle for DelayNode {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DelayNode {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "DelayNode"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DelayNode {
    /// `new DelayNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DelayNode", throws))]
    pub fn new(scope: &Window, context: &BaseAudioContext) -> Result<DelayNode, JsError> {
        let _ = context;
        match scope.absent {}
    }

    /// `new DelayNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DelayNode", throws))]
    pub fn new_with_options(
        scope: &Window,
        context: &BaseAudioContext,
        options: &DelayOptions,
    ) -> Result<DelayNode, JsError> {
        let _ = (context, options);
        match scope.absent {}
    }

    /// `DelayNode.delayTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "delayTime"))]
    pub fn delay_time(&self) -> AudioParam {
        match self.absent {}
    }
}

/// `DynamicsCompressorNode`: [MDN](https://developer.mozilla.org/docs/Web/API/DynamicsCompressorNode).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "DynamicsCompressorNode"))]
pub struct DynamicsCompressorNode {
    pub(in crate::web::sys) parent: AudioNode,
}

impl std::ops::Deref for DynamicsCompressorNode {
    type Target = AudioNode;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &AudioNode {
        &self.parent
    }
}

impl Clone for DynamicsCompressorNode {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DynamicsCompressorNode {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DynamicsCompressorNode {}

impl Handle for DynamicsCompressorNode {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DynamicsCompressorNode {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "DynamicsCompressorNode"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DynamicsCompressorNode {
    /// `new DynamicsCompressorNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "DynamicsCompressorNode", throws)
    )]
    pub fn new(
        scope: &Window,
        context: &BaseAudioContext,
    ) -> Result<DynamicsCompressorNode, JsError> {
        let _ = context;
        match scope.absent {}
    }

    /// `new DynamicsCompressorNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "DynamicsCompressorNode", throws)
    )]
    pub fn new_with_options(
        scope: &Window,
        context: &BaseAudioContext,
        options: &DynamicsCompressorOptions,
    ) -> Result<DynamicsCompressorNode, JsError> {
        let _ = (context, options);
        match scope.absent {}
    }

    /// `DynamicsCompressorNode.threshold`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "threshold"))]
    pub fn threshold(&self) -> AudioParam {
        match self.absent {}
    }

    /// `DynamicsCompressorNode.knee`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "knee"))]
    pub fn knee(&self) -> AudioParam {
        match self.absent {}
    }

    /// `DynamicsCompressorNode.ratio`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ratio"))]
    pub fn ratio(&self) -> AudioParam {
        match self.absent {}
    }

    /// `DynamicsCompressorNode.reduction`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "reduction"))]
    pub fn reduction(&self) -> f32 {
        match self.absent {}
    }

    /// `DynamicsCompressorNode.attack`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "attack"))]
    pub fn attack(&self) -> AudioParam {
        match self.absent {}
    }

    /// `DynamicsCompressorNode.release`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "release"))]
    pub fn release(&self) -> AudioParam {
        match self.absent {}
    }
}
