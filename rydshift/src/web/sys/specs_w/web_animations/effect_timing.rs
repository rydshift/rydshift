// What `web-animations` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `EffectTiming`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct EffectTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "fill"))]
    pub fill: Option<FillMode>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "iterationStart"))]
    pub iteration_start: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "iterations"))]
    pub iterations: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "direction"))]
    pub direction: Option<PlaybackDirection>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "easing"))]
    pub easing: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "delay"))]
    pub delay: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "endDelay"))]
    pub end_delay: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "playbackRate"))]
    pub playback_rate: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "duration"))]
    pub duration: Option<UnrestrictedDoubleOrCssNumericValueOrString>,
}

/// The dictionary `ComputedEffectTiming`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ComputedEffectTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "fill"))]
    pub fill: Option<FillMode>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "iterationStart"))]
    pub iteration_start: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "iterations"))]
    pub iterations: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "direction"))]
    pub direction: Option<PlaybackDirection>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "easing"))]
    pub easing: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "delay"))]
    pub delay: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "endDelay"))]
    pub end_delay: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "playbackRate"))]
    pub playback_rate: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "duration"))]
    pub duration: Option<UnrestrictedDoubleOrCssNumericValueOrString>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "progress"))]
    pub progress: Option<Option<f64>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "currentIteration"))]
    pub current_iteration: Option<Option<f64>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "startTime"))]
    pub start_time: Option<CssNumberish>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "endTime"))]
    pub end_time: Option<CssNumberish>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "activeDuration"))]
    pub active_duration: Option<CssNumberish>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "localTime"))]
    pub local_time: Option<Option<CssNumberish>>,
}

/// The dictionary `OptionalEffectTiming`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct OptionalEffectTiming {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "delay"))]
    pub delay: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "endDelay"))]
    pub end_delay: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "fill"))]
    pub fill: Option<FillMode>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "iterationStart"))]
    pub iteration_start: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "iterations"))]
    pub iterations: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "duration"))]
    pub duration: Option<UnrestrictedDoubleOrString>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "direction"))]
    pub direction: Option<PlaybackDirection>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "easing"))]
    pub easing: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "playbackRate"))]
    pub playback_rate: Option<f64>,
}

/// The dictionary `KeyframeEffectOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct KeyframeEffectOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "fill"))]
    pub fill: Option<FillMode>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "iterationStart"))]
    pub iteration_start: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "iterations"))]
    pub iterations: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "direction"))]
    pub direction: Option<PlaybackDirection>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "easing"))]
    pub easing: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "delay"))]
    pub delay: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "endDelay"))]
    pub end_delay: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "playbackRate"))]
    pub playback_rate: Option<f64>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "duration"))]
    pub duration: Option<UnrestrictedDoubleOrCssNumericValueOrString>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composite"))]
    pub composite: Option<CompositeOperation>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "pseudoElement"))]
    pub pseudo_element: Option<Option<String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "iterationComposite"))]
    pub iteration_composite: Option<
        crate::web::host::Detected<
            crate::web::sys::features::KeyframeEffectOptionsIterationComposite,
            IterationCompositeOperation,
        >,
    >,
}

/// The enumeration `CompositeOperation`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CompositeOperation {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "replace"))]
    Replace,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "add"))]
    Add,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "accumulate"))]
    Accumulate,
}

/// The enumeration `FillMode`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FillMode {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "forwards"))]
    Forwards,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "backwards"))]
    Backwards,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "both"))]
    Both,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "auto"))]
    Auto,
}

/// The enumeration `PlaybackDirection`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PlaybackDirection {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "normal"))]
    Normal,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "reverse"))]
    Reverse,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "alternate"))]
    Alternate,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "alternate-reverse"))]
    AlternateReverse,
}
