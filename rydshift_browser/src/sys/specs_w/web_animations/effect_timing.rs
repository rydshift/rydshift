// What `web-animations` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `EffectTiming`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct EffectTiming {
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
}

/// The dictionary `ComputedEffectTiming`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ComputedEffectTiming {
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
    #[cfg_attr(rydshift, rydshift::host(member = "progress"))]
    pub progress: Option<Option<f64>>,
    #[cfg_attr(rydshift, rydshift::host(member = "currentIteration"))]
    pub current_iteration: Option<Option<f64>>,
    #[cfg_attr(rydshift, rydshift::host(member = "startTime"))]
    pub start_time: Option<CssNumberish>,
    #[cfg_attr(rydshift, rydshift::host(member = "endTime"))]
    pub end_time: Option<CssNumberish>,
    #[cfg_attr(rydshift, rydshift::host(member = "activeDuration"))]
    pub active_duration: Option<CssNumberish>,
    #[cfg_attr(rydshift, rydshift::host(member = "localTime"))]
    pub local_time: Option<Option<CssNumberish>>,
}

/// The dictionary `OptionalEffectTiming`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct OptionalEffectTiming {
    #[cfg_attr(rydshift, rydshift::host(member = "delay"))]
    pub delay: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "endDelay"))]
    pub end_delay: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "fill"))]
    pub fill: Option<FillMode>,
    #[cfg_attr(rydshift, rydshift::host(member = "iterationStart"))]
    pub iteration_start: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "iterations"))]
    pub iterations: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "duration"))]
    pub duration: Option<UnrestrictedDoubleOrString>,
    #[cfg_attr(rydshift, rydshift::host(member = "direction"))]
    pub direction: Option<PlaybackDirection>,
    #[cfg_attr(rydshift, rydshift::host(member = "easing"))]
    pub easing: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "playbackRate"))]
    pub playback_rate: Option<f64>,
}

/// The dictionary `KeyframeEffectOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct KeyframeEffectOptions {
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
}

/// The enumeration `CompositeOperation`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CompositeOperation {
    #[cfg_attr(rydshift, rydshift::host(value = "replace"))]
    Replace,
    #[cfg_attr(rydshift, rydshift::host(value = "add"))]
    Add,
    #[cfg_attr(rydshift, rydshift::host(value = "accumulate"))]
    Accumulate,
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

/// The enumeration `FillMode`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FillMode {
    #[cfg_attr(rydshift, rydshift::host(value = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift::host(value = "forwards"))]
    Forwards,
    #[cfg_attr(rydshift, rydshift::host(value = "backwards"))]
    Backwards,
    #[cfg_attr(rydshift, rydshift::host(value = "both"))]
    Both,
    #[cfg_attr(rydshift, rydshift::host(value = "auto"))]
    Auto,
}
