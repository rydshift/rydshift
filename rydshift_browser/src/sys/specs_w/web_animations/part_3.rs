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

/// The dictionary `KeyframeAnimationOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct KeyframeAnimationOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "fill"))]
    pub fill: Option<FillMode>,
    #[cfg_attr(rydshift, rydshift::host(member = "iterationStart"))]
    pub iteration_start: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "iterations"))]
    pub iterations: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "direction"))]
    pub direction: Option<PlaybackDirection>,
    #[cfg_attr(rydshift, rydshift::host(member = "easing"))]
    pub easing: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "delay"))]
    pub delay: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "endDelay"))]
    pub end_delay: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "playbackRate"))]
    pub playback_rate: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "duration"))]
    pub duration: Option<UnrestrictedDoubleOrCssNumericValueOrString>,
    #[cfg_attr(rydshift, rydshift::host(member = "composite"))]
    pub composite: Option<CompositeOperation>,
    #[cfg_attr(rydshift, rydshift::host(member = "pseudoElement"))]
    pub pseudo_element: Option<Option<String>>,
    #[cfg_attr(rydshift, rydshift::host(member = "iterationComposite"))]
    pub iteration_composite: Option<
        crate::Detected<
            crate::features::KeyframeEffectOptionsIterationComposite,
            IterationCompositeOperation,
        >,
    >,
    #[cfg_attr(rydshift, rydshift::host(member = "id"))]
    pub id: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "timeline"))]
    pub timeline: Option<
        crate::Detected<
            crate::features::KeyframeAnimationOptionsTimeline,
            Option<AnimationTimeline>,
        >,
    >,
    #[cfg_attr(rydshift, rydshift::host(member = "rangeStart"))]
    pub range_start: Option<
        crate::Detected<
            crate::features::KeyframeAnimationOptionsRangeStart,
            TimelineRangeOffsetOrCssNumericValueOrCssKeywordValueOrString,
        >,
    >,
    #[cfg_attr(rydshift, rydshift::host(member = "rangeEnd"))]
    pub range_end: Option<
        crate::Detected<
            crate::features::KeyframeAnimationOptionsRangeEnd,
            TimelineRangeOffsetOrCssNumericValueOrCssKeywordValueOrString,
        >,
    >,
    #[cfg_attr(rydshift, rydshift::host(member = "trigger"))]
    pub trigger: Option<Option<AnimationTrigger>>,
}

/// The dictionary `GetAnimationsOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct GetAnimationsOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "subtree"))]
    pub subtree: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "pseudoElement"))]
    pub pseudo_element: Option<Option<String>>,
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
