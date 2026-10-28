// What `web-animations` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.timeline`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "timeline"))]
    pub fn timeline(&self) -> DocumentTimeline {
        match self.absent {}
    }

    /// `Document.getAnimations`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAnimations"))]
    pub fn get_animations(&self) -> Vec<Animation> {
        match self.absent {}
    }
}

impl ShadowRoot {
    /// `ShadowRoot.getAnimations`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAnimations"))]
    pub fn get_animations(&self) -> Vec<Animation> {
        match self.absent {}
    }
}

impl Element {
    /// `Element.animate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "animate", throws))]
    pub fn animate(&self, keyframes: &JsValue) -> Result<Animation, JsError> {
        let _ = keyframes;
        match self.absent {}
    }

    /// `Element.animate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "animate", throws))]
    pub fn animate_with_options(
        &self,
        keyframes: &JsValue,
        options: UnrestrictedDoubleOrKeyframeAnimationOptions,
    ) -> Result<Animation, JsError> {
        let _ = (keyframes, options);
        match self.absent {}
    }

    /// `Element.getAnimations`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAnimations", throws))]
    pub fn get_animations(&self) -> Result<Vec<Animation>, SyntaxError> {
        match self.absent {}
    }

    /// `Element.getAnimations`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAnimations", throws))]
    pub fn get_animations_with_options(
        &self,
        options: &GetAnimationsOptions,
    ) -> Result<Vec<Animation>, SyntaxError> {
        let _ = options;
        match self.absent {}
    }
}

/// `AnimationTimeline`: [MDN](https://developer.mozilla.org/docs/Web/API/AnimationTimeline).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AnimationTimeline"))]
pub struct AnimationTimeline {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for AnimationTimeline {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AnimationTimeline {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AnimationTimeline {}

impl Handle for AnimationTimeline {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AnimationTimeline {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AnimationTimeline"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `DocumentTimeline`: [MDN](https://developer.mozilla.org/docs/Web/API/DocumentTimeline).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "DocumentTimeline"))]
pub struct DocumentTimeline {
    pub(in crate::web::sys) parent: AnimationTimeline,
}

impl std::ops::Deref for DocumentTimeline {
    type Target = AnimationTimeline;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &AnimationTimeline {
        &self.parent
    }
}

impl Clone for DocumentTimeline {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DocumentTimeline {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DocumentTimeline {}

impl Handle for DocumentTimeline {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DocumentTimeline {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "DocumentTimeline"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DocumentTimeline {
    /// `new DocumentTimeline(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DocumentTimeline", throws))]
    pub fn new(scope: &Window) -> Result<DocumentTimeline, JsError> {
        match scope.absent {}
    }

    /// `new DocumentTimeline(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "DocumentTimeline", throws))]
    pub fn new_with_options(
        scope: &Window,
        options: &DocumentTimelineOptions,
    ) -> Result<DocumentTimeline, JsError> {
        let _ = options;
        match scope.absent {}
    }
}
