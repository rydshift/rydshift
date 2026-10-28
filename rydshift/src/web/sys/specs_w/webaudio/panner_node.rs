// What `webaudio` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `PannerNode`: [MDN](https://developer.mozilla.org/docs/Web/API/PannerNode).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PannerNode"))]
pub struct PannerNode {
    pub(in crate::web::sys) parent: AudioNode,
}

impl std::ops::Deref for PannerNode {
    type Target = AudioNode;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &AudioNode {
        &self.parent
    }
}

impl Clone for PannerNode {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PannerNode {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PannerNode {}

impl Handle for PannerNode {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PannerNode {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PannerNode"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PannerNode {
    /// `new PannerNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "PannerNode", throws))]
    pub fn new(scope: &Window, context: &BaseAudioContext) -> Result<PannerNode, JsError> {
        let _ = context;
        match scope.absent {}
    }

    /// `new PannerNode(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "PannerNode", throws))]
    pub fn new_with_options(
        scope: &Window,
        context: &BaseAudioContext,
        options: &PannerOptions,
    ) -> Result<PannerNode, JsError> {
        let _ = (context, options);
        match scope.absent {}
    }

    /// `PannerNode.panningModel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "panningModel"))]
    pub fn panning_model(&self) -> PanningModelType {
        match self.absent {}
    }

    /// `PannerNode.panningModel`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "panningModel"))]
    pub fn set_panning_model(&self, value: PanningModelType) {
        let _ = value;
        match self.absent {}
    }

    /// `PannerNode.positionX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "positionX"))]
    pub fn position_x(&self) -> AudioParam {
        match self.absent {}
    }

    /// `PannerNode.positionY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "positionY"))]
    pub fn position_y(&self) -> AudioParam {
        match self.absent {}
    }

    /// `PannerNode.positionZ`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "positionZ"))]
    pub fn position_z(&self) -> AudioParam {
        match self.absent {}
    }

    /// `PannerNode.orientationX`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "orientationX"))]
    pub fn orientation_x(&self) -> AudioParam {
        match self.absent {}
    }

    /// `PannerNode.orientationY`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "orientationY"))]
    pub fn orientation_y(&self) -> AudioParam {
        match self.absent {}
    }

    /// `PannerNode.orientationZ`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "orientationZ"))]
    pub fn orientation_z(&self) -> AudioParam {
        match self.absent {}
    }
}

impl PannerNode {
    /// `PannerNode.distanceModel`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "distanceModel"))]
    pub fn distance_model(&self) -> DistanceModelType {
        match self.absent {}
    }

    /// `PannerNode.distanceModel`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "distanceModel"))]
    pub fn set_distance_model(&self, value: DistanceModelType) {
        let _ = value;
        match self.absent {}
    }

    /// `PannerNode.refDistance`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "refDistance"))]
    pub fn ref_distance(&self) -> f64 {
        match self.absent {}
    }

    /// `PannerNode.refDistance`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "refDistance"))]
    pub fn set_ref_distance(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `PannerNode.maxDistance`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "maxDistance"))]
    pub fn max_distance(&self) -> f64 {
        match self.absent {}
    }

    /// `PannerNode.maxDistance`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "maxDistance"))]
    pub fn set_max_distance(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `PannerNode.rolloffFactor`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rolloffFactor"))]
    pub fn rolloff_factor(&self) -> f64 {
        match self.absent {}
    }

    /// `PannerNode.rolloffFactor`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "rolloffFactor"))]
    pub fn set_rolloff_factor(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `PannerNode.coneInnerAngle`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "coneInnerAngle"))]
    pub fn cone_inner_angle(&self) -> f64 {
        match self.absent {}
    }

    /// `PannerNode.coneInnerAngle`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "coneInnerAngle"))]
    pub fn set_cone_inner_angle(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}
