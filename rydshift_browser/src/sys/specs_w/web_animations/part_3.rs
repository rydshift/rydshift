// What `web-animations` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl KeyframeEffect {
    /// `new KeyframeEffect(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "KeyframeEffect", throws))]
    pub fn new_with_element_and_object(
        scope: &Window,
        target: Option<&Element>,
        keyframes: &JsValue,
    ) -> Result<KeyframeEffect, JsError> {
        let _ = (target, keyframes);
        match scope.absent {}
    }

    /// `new KeyframeEffect(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "KeyframeEffect", throws))]
    pub fn new_with_element_and_object_and_unrestricted_double_or_keyframe_effect_options(
        scope: &Window,
        target: Option<&Element>,
        keyframes: &JsValue,
        options: UnrestrictedDoubleOrKeyframeEffectOptions,
    ) -> Result<KeyframeEffect, JsError> {
        let _ = (target, keyframes, options);
        match scope.absent {}
    }

    /// `new KeyframeEffect(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "KeyframeEffect", throws))]
    pub fn new_with_keyframe_effect(
        scope: &Window,
        source: &KeyframeEffect,
    ) -> Result<KeyframeEffect, JsError> {
        let _ = source;
        match scope.absent {}
    }

    /// `KeyframeEffect.target`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "target"))]
    pub fn target(&self) -> Option<Element> {
        match self.absent {}
    }

    /// `KeyframeEffect.target`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "target"))]
    pub fn set_target(&self, value: Option<&Element>) {
        let _ = value;
        match self.absent {}
    }

    /// `KeyframeEffect.pseudoElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "pseudoElement"))]
    pub fn pseudo_element(&self) -> Option<String> {
        match self.absent {}
    }

    /// `KeyframeEffect.pseudoElement`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "pseudoElement"))]
    pub fn set_pseudo_element(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `KeyframeEffect.composite`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "composite"))]
    pub fn composite(&self) -> CompositeOperation {
        match self.absent {}
    }

    /// `KeyframeEffect.composite`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "composite"))]
    pub fn set_composite(&self, value: CompositeOperation) {
        let _ = value;
        match self.absent {}
    }

    /// `KeyframeEffect.getKeyframes`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getKeyframes"))]
    pub fn get_keyframes(&self) -> Vec<JsValue> {
        match self.absent {}
    }
}

impl KeyframeEffect {
    /// `KeyframeEffect.setKeyframes`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "setKeyframes", throws))]
    pub fn set_keyframes(&self, keyframes: &JsValue) -> Result<(), JsError> {
        let _ = keyframes;
        match self.absent {}
    }
}

impl Document {
    /// `Document.timeline`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "timeline"))]
    pub fn timeline(&self) -> DocumentTimeline {
        match self.absent {}
    }

    /// `Document.getAnimations`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getAnimations"))]
    pub fn get_animations(&self) -> Vec<Animation> {
        match self.absent {}
    }
}

impl ShadowRoot {
    /// `ShadowRoot.getAnimations`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getAnimations"))]
    pub fn get_animations(&self) -> Vec<Animation> {
        match self.absent {}
    }
}

impl Element {
    /// `Element.animate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "animate", throws))]
    pub fn animate(&self, keyframes: &JsValue) -> Result<Animation, JsError> {
        let _ = keyframes;
        match self.absent {}
    }

    /// `Element.animate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "animate", throws))]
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
    #[cfg_attr(rydshift, rydshift::host(method = "getAnimations", throws))]
    pub fn get_animations(&self) -> Result<Vec<Animation>, SyntaxError> {
        match self.absent {}
    }

    /// `Element.getAnimations`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getAnimations", throws))]
    pub fn get_animations_with_options(
        &self,
        options: &GetAnimationsOptions,
    ) -> Result<Vec<Animation>, SyntaxError> {
        let _ = options;
        match self.absent {}
    }
}

/// The dictionary `DocumentTimelineOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct DocumentTimelineOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "originTime"))]
    pub origin_time: Option<f64>,
}

/// The enumeration `AnimationPlayState`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AnimationPlayState {
    #[cfg_attr(rydshift, rydshift::host(value = "idle"))]
    Idle,
    #[cfg_attr(rydshift, rydshift::host(value = "running"))]
    Running,
    #[cfg_attr(rydshift, rydshift::host(value = "paused"))]
    Paused,
    #[cfg_attr(rydshift, rydshift::host(value = "finished"))]
    Finished,
}

/// The enumeration `AnimationReplaceState`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum AnimationReplaceState {
    #[cfg_attr(rydshift, rydshift::host(value = "active"))]
    Active,
    #[cfg_attr(rydshift, rydshift::host(value = "removed"))]
    Removed,
    #[cfg_attr(rydshift, rydshift::host(value = "persisted"))]
    Persisted,
}
