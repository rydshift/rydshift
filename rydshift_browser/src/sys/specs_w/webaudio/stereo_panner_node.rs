// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `StereoPannerNode`: [MDN](https://developer.mozilla.org/docs/Web/API/StereoPannerNode).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "StereoPannerNode"))]
pub struct StereoPannerNode {
    pub(in crate::sys) parent: AudioNode,
}

impl std::ops::Deref for StereoPannerNode {
    type Target = AudioNode;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &AudioNode {
        &self.parent
    }
}

impl Clone for StereoPannerNode {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for StereoPannerNode {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for StereoPannerNode {}

impl Handle for StereoPannerNode {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for StereoPannerNode {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "StereoPannerNode"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl StereoPannerNode {
    /// `new StereoPannerNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "StereoPannerNode", throws))]
    pub fn new(scope: &Window, context: &BaseAudioContext) -> Result<StereoPannerNode, JsError> {
        let _ = context;
        match scope.absent {}
    }

    /// `new StereoPannerNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "StereoPannerNode", throws))]
    pub fn new_with_options(
        scope: &Window,
        context: &BaseAudioContext,
        options: &StereoPannerOptions,
    ) -> Result<StereoPannerNode, JsError> {
        let _ = (context, options);
        match scope.absent {}
    }

    /// `StereoPannerNode.pan`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "pan"))]
    pub fn pan(&self) -> AudioParam {
        match self.absent {}
    }
}

/// `WaveShaperNode`: [MDN](https://developer.mozilla.org/docs/Web/API/WaveShaperNode).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "WaveShaperNode"))]
pub struct WaveShaperNode {
    pub(in crate::sys) parent: AudioNode,
}

impl std::ops::Deref for WaveShaperNode {
    type Target = AudioNode;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &AudioNode {
        &self.parent
    }
}

impl Clone for WaveShaperNode {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WaveShaperNode {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WaveShaperNode {}

impl Handle for WaveShaperNode {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WaveShaperNode {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "WaveShaperNode"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl WaveShaperNode {
    /// `new WaveShaperNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "WaveShaperNode", throws))]
    pub fn new(scope: &Window, context: &BaseAudioContext) -> Result<WaveShaperNode, JsError> {
        let _ = context;
        match scope.absent {}
    }

    /// `new WaveShaperNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "WaveShaperNode", throws))]
    pub fn new_with_options(
        scope: &Window,
        context: &BaseAudioContext,
        options: &WaveShaperOptions,
    ) -> Result<WaveShaperNode, JsError> {
        let _ = (context, options);
        match scope.absent {}
    }

    /// `WaveShaperNode.curve`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "curve"))]
    pub fn curve(&self) -> JsValue {
        match self.absent {}
    }

    /// `WaveShaperNode.curve`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "curve"))]
    pub fn set_curve(&self, value: &JsValue) {
        let _ = value;
        match self.absent {}
    }

    /// `WaveShaperNode.oversample`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "oversample"))]
    pub fn oversample(&self) -> OverSampleType {
        match self.absent {}
    }

    /// `WaveShaperNode.oversample`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "oversample"))]
    pub fn set_oversample(&self, value: OverSampleType) {
        let _ = value;
        match self.absent {}
    }
}
