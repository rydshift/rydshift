// What `svg-animations` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgsvgElement {
    /// `SVGSVGElement.pauseAnimations`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "pauseAnimations"))]
    pub fn pause_animations(&self) {
        match self.absent {}
    }

    /// `SVGSVGElement.unpauseAnimations`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "unpauseAnimations"))]
    pub fn unpause_animations(&self) {
        match self.absent {}
    }

    /// `SVGSVGElement.animationsPaused`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "animationsPaused"))]
    pub fn animations_paused(&self) -> bool {
        match self.absent {}
    }

    /// `SVGSVGElement.getCurrentTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getCurrentTime"))]
    pub fn get_current_time(&self) -> f32 {
        match self.absent {}
    }

    /// `SVGSVGElement.setCurrentTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setCurrentTime"))]
    pub fn set_current_time(&self, seconds: f32) {
        let _ = seconds;
        match self.absent {}
    }
}

/// `TimeEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/TimeEvent).
/// Shipped by Gecko, not by every engine (browser-compat-data `api.TimeEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "TimeEvent"))]
pub struct TimeEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for TimeEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for TimeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TimeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TimeEvent {}

impl Handle for TimeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TimeEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TimeEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TimeEvent {
    /// `TimeEvent.detail`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.TimeEvent.detail`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "detail"))]
    pub fn detail(&self) -> i32 {
        match self.absent {}
    }

    /// `TimeEvent.initTimeEvent`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.TimeEvent.initTimeEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initTimeEvent"))]
    pub fn init_time_event(&self, type_arg: &str) {
        let _ = type_arg;
        match self.absent {}
    }

    /// `TimeEvent.initTimeEvent`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.TimeEvent.initTimeEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initTimeEvent"))]
    pub fn init_time_event_with_view_arg(&self, type_arg: &str, view_arg: Option<&Window>) {
        let _ = (type_arg, view_arg);
        match self.absent {}
    }

    /// `TimeEvent.initTimeEvent`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.TimeEvent.initTimeEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "initTimeEvent"))]
    pub fn init_time_event_with_view_arg_and_detail_arg(
        &self,
        type_arg: &str,
        view_arg: Option<&Window>,
        detail_arg: i32,
    ) {
        let _ = (type_arg, view_arg, detail_arg);
        match self.absent {}
    }
}

/// `SVGAnimationElement`: [MDN](https://developer.mozilla.org/docs/Web/API/SVGAnimationElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SVGAnimationElement"))]
pub struct SvgAnimationElement {
    pub(in crate::web::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgAnimationElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgAnimationElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgAnimationElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgAnimationElement {}

impl Handle for SvgAnimationElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgAnimationElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SVGAnimationElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
