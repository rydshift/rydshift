// What `svg-animations` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `TimeEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/TimeEvent).
/// Shipped by Gecko, not by every engine (browser-compat-data `api.TimeEvent`).
#[cfg_attr(rydshift, rydshift::host(interface = "TimeEvent"))]
pub struct TimeEvent {
    pub(in crate::sys) parent: Event,
}

impl std::ops::Deref for TimeEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for TimeEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TimeEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TimeEvent {}

impl Handle for TimeEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TimeEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "TimeEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TimeEvent {
    /// `TimeEvent.detail`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.TimeEvent.detail`).
    #[cfg_attr(rydshift, rydshift::host(getter = "detail"))]
    pub fn detail(&self) -> i32 {
        match self.absent {}
    }

    /// `TimeEvent.initTimeEvent`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.TimeEvent.initTimeEvent`).
    #[cfg_attr(rydshift, rydshift::host(method = "initTimeEvent"))]
    pub fn init_time_event(&self, type_arg: &str) {
        let _ = type_arg;
        match self.absent {}
    }

    /// `TimeEvent.initTimeEvent`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.TimeEvent.initTimeEvent`).
    #[cfg_attr(rydshift, rydshift::host(method = "initTimeEvent"))]
    pub fn init_time_event_with_view_arg(&self, type_arg: &str, view_arg: Option<&Window>) {
        let _ = (type_arg, view_arg);
        match self.absent {}
    }

    /// `TimeEvent.initTimeEvent`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.TimeEvent.initTimeEvent`).
    #[cfg_attr(rydshift, rydshift::host(method = "initTimeEvent"))]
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
#[cfg_attr(rydshift, rydshift::host(interface = "SVGAnimationElement"))]
pub struct SvgAnimationElement {
    pub(in crate::sys) parent: SvgElement,
}

impl std::ops::Deref for SvgAnimationElement {
    type Target = SvgElement;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &SvgElement {
        &self.parent
    }
}

impl Clone for SvgAnimationElement {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SvgAnimationElement {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SvgAnimationElement {}

impl Handle for SvgAnimationElement {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SvgAnimationElement {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "SVGAnimationElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl SvgAnimationElement {
    /// `SVGAnimationElement.targetElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "targetElement"))]
    pub fn target_element(&self) -> Option<SvgElement> {
        match self.absent {}
    }

    /// `SVGAnimationElement.getStartTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getStartTime", throws))]
    pub fn get_start_time(&self) -> Result<f32, JsError> {
        match self.absent {}
    }

    /// `SVGAnimationElement.getCurrentTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getCurrentTime"))]
    pub fn get_current_time(&self) -> f32 {
        match self.absent {}
    }

    /// `SVGAnimationElement.getSimpleDuration`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getSimpleDuration", throws))]
    pub fn get_simple_duration(&self) -> Result<f32, JsError> {
        match self.absent {}
    }

    /// `SVGAnimationElement.beginElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "beginElement", throws))]
    pub fn begin_element(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `SVGAnimationElement.beginElementAt`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "beginElementAt", throws))]
    pub fn begin_element_at(&self, offset: f32) -> Result<(), JsError> {
        let _ = offset;
        match self.absent {}
    }

    /// `SVGAnimationElement.endElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "endElement", throws))]
    pub fn end_element(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `SVGAnimationElement.endElementAt`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "endElementAt", throws))]
    pub fn end_element_at(&self, offset: f32) -> Result<(), JsError> {
        let _ = offset;
        match self.absent {}
    }
}
