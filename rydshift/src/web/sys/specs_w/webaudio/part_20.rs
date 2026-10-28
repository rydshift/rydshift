// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl PannerNode {
    /// `PannerNode.coneOuterAngle`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "coneOuterAngle"))]
    pub fn cone_outer_angle(&self) -> f64 {
        match self.absent {}
    }

    /// `PannerNode.coneOuterAngle`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "coneOuterAngle"))]
    pub fn set_cone_outer_angle(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `PannerNode.coneOuterGain`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "coneOuterGain"))]
    pub fn cone_outer_gain(&self) -> f64 {
        match self.absent {}
    }

    /// `PannerNode.coneOuterGain`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "coneOuterGain"))]
    pub fn set_cone_outer_gain(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `PannerNode.setPosition`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PannerNode.setPosition`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setPosition"))]
    pub fn set_position(&self, x: f32, y: f32, z: f32) {
        let _ = (x, y, z);
        match self.absent {}
    }

    /// `PannerNode.setOrientation`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PannerNode.setOrientation`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setOrientation"))]
    pub fn set_orientation(&self, x: f32, y: f32, z: f32) {
        let _ = (x, y, z);
        match self.absent {}
    }
}

/// `PeriodicWave`: [MDN](https://developer.mozilla.org/docs/Web/API/PeriodicWave).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PeriodicWave"))]
pub struct PeriodicWave {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for PeriodicWave {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PeriodicWave {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PeriodicWave {}

impl Handle for PeriodicWave {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PeriodicWave {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PeriodicWave"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PeriodicWave {
    /// `new PeriodicWave(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "PeriodicWave", throws))]
    pub fn new(scope: &Window, context: &BaseAudioContext) -> Result<PeriodicWave, JsError> {
        let _ = context;
        match scope.absent {}
    }

    /// `new PeriodicWave(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "PeriodicWave", throws))]
    pub fn new_with_options(
        scope: &Window,
        context: &BaseAudioContext,
        options: &PeriodicWaveOptions,
    ) -> Result<PeriodicWave, JsError> {
        let _ = (context, options);
        match scope.absent {}
    }
}

/// `ScriptProcessorNode`: [MDN](https://developer.mozilla.org/docs/Web/API/ScriptProcessorNode).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ScriptProcessorNode`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ScriptProcessorNode"))]
pub struct ScriptProcessorNode {
    pub(in crate::web::sys) parent: AudioNode,
}

impl std::ops::Deref for ScriptProcessorNode {
    type Target = AudioNode;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &AudioNode {
        &self.parent
    }
}

impl Clone for ScriptProcessorNode {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ScriptProcessorNode {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ScriptProcessorNode {}

impl Handle for ScriptProcessorNode {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ScriptProcessorNode {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ScriptProcessorNode"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ScriptProcessorNode {
    /// `ScriptProcessorNode.onaudioprocess`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ScriptProcessorNode.audioprocess_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onaudioprocess"))]
    pub fn onaudioprocess(&self) -> JsValue {
        match self.absent {}
    }

    /// `ScriptProcessorNode.onaudioprocess`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ScriptProcessorNode.audioprocess_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onaudioprocess"))]
    pub fn set_onaudioprocess(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `ScriptProcessorNode.bufferSize`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ScriptProcessorNode.bufferSize`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "bufferSize"))]
    pub fn buffer_size(&self) -> i32 {
        match self.absent {}
    }
}
