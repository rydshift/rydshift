// What `web-animations-2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl AnimationTimeline {
    /// `AnimationTimeline.currentTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "currentTime"))]
    pub fn current_time(&self) -> Option<CssNumberish> {
        match self.absent {}
    }

    /// `AnimationTimeline.duration`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.AnimationTimeline.duration`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "duration"))]
    pub fn duration(
        &self,
        feature: crate::web::sys::features::AnimationTimelineDuration,
    ) -> Option<CssNumberish> {
        let _ = feature;
        match self.absent {}
    }
}

impl Animation {
    /// `Animation.startTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "startTime"))]
    pub fn start_time(&self) -> Option<CssNumberish> {
        match self.absent {}
    }

    /// `Animation.startTime`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "startTime"))]
    pub fn set_start_time(&self, value: Option<CssNumberish>) {
        let _ = value;
        match self.absent {}
    }

    /// `Animation.currentTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "currentTime"))]
    pub fn current_time(&self) -> Option<CssNumberish> {
        match self.absent {}
    }

    /// `Animation.currentTime`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "currentTime"))]
    pub fn set_current_time(&self, value: Option<CssNumberish>) {
        let _ = value;
        match self.absent {}
    }

    /// `Animation.overallProgress`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Animation.overallProgress`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "overallProgress"))]
    pub fn overall_progress(
        &self,
        feature: crate::web::sys::features::AnimationOverallProgress,
    ) -> Option<f64> {
        let _ = feature;
        match self.absent {}
    }
}

impl KeyframeEffect {
    /// `KeyframeEffect.iterationComposite`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.KeyframeEffect.iterationComposite`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "iterationComposite"))]
    pub fn iteration_composite(
        &self,
        feature: crate::web::sys::features::KeyframeEffectIterationComposite,
    ) -> IterationCompositeOperation {
        let _ = feature;
        match self.absent {}
    }

    /// `KeyframeEffect.iterationComposite`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.KeyframeEffect.iterationComposite`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "iterationComposite"))]
    pub fn set_iteration_composite(
        &self,
        feature: crate::web::sys::features::KeyframeEffectIterationComposite,
        value: IterationCompositeOperation,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `AnimationPlaybackEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/AnimationPlaybackEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AnimationPlaybackEvent"))]
pub struct AnimationPlaybackEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for AnimationPlaybackEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for AnimationPlaybackEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AnimationPlaybackEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AnimationPlaybackEvent {}

impl Handle for AnimationPlaybackEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AnimationPlaybackEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AnimationPlaybackEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AnimationPlaybackEvent {
    /// `new AnimationPlaybackEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "AnimationPlaybackEvent", throws)
    )]
    pub fn new(scope: &Window, type_: &str) -> Result<AnimationPlaybackEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new AnimationPlaybackEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(constructor = "AnimationPlaybackEvent", throws)
    )]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &AnimationPlaybackEventInit,
    ) -> Result<AnimationPlaybackEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `AnimationPlaybackEvent.currentTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "currentTime"))]
    pub fn current_time(&self) -> Option<CssNumberish> {
        match self.absent {}
    }

    /// `AnimationPlaybackEvent.timelineTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "timelineTime"))]
    pub fn timeline_time(&self) -> Option<CssNumberish> {
        match self.absent {}
    }
}

/// The enumeration `IterationCompositeOperation`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum IterationCompositeOperation {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "replace"))]
    Replace,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "accumulate"))]
    Accumulate,
}

/// The dictionary `AnimationPlaybackEventInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct AnimationPlaybackEventInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "currentTime"))]
    pub current_time: Option<Option<CssNumberish>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "timelineTime"))]
    pub timeline_time: Option<Option<CssNumberish>>,
}
