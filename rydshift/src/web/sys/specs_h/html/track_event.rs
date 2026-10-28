// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `TrackEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/TrackEvent).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "TrackEvent"))]
pub struct TrackEvent {
    pub(in crate::web::sys) parent: Event,
}

impl std::ops::Deref for TrackEvent {
    type Target = Event;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Event {
        &self.parent
    }
}

impl Clone for TrackEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TrackEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TrackEvent {}

impl Handle for TrackEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TrackEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TrackEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TrackEvent {
    /// `new TrackEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "TrackEvent", throws))]
    pub fn new(scope: &Window, type_: &str) -> Result<TrackEvent, JsError> {
        let _ = type_;
        match scope.absent {}
    }

    /// `new TrackEvent(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "TrackEvent", throws))]
    pub fn new_with_event_init_dict(
        scope: &Window,
        type_: &str,
        event_init_dict: &TrackEventInit,
    ) -> Result<TrackEvent, JsError> {
        let _ = (type_, event_init_dict);
        match scope.absent {}
    }

    /// `TrackEvent.track`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "track"))]
    pub fn track(&self) -> Option<VideoTrackOrAudioTrackOrTextTrack> {
        match self.absent {}
    }
}

/// `HTMLMapElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLMapElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLMapElement"))]
pub struct HtmlMapElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlMapElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlMapElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlMapElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlMapElement {}

impl Handle for HtmlMapElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlMapElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLMapElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl HtmlMapElement {
    /// `HTMLMapElement.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `HTMLMapElement.name`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "name"))]
    pub fn set_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMapElement.areas`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "areas"))]
    pub fn areas(&self) -> HtmlCollection {
        match self.absent {}
    }
}

/// `HTMLAreaElement`: [MDN](https://developer.mozilla.org/docs/Web/API/HTMLAreaElement).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "HTMLAreaElement"))]
pub struct HtmlAreaElement {
    pub(in crate::web::sys) parent: HtmlElement,
}

impl std::ops::Deref for HtmlAreaElement {
    type Target = HtmlElement;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &HtmlElement {
        &self.parent
    }
}

impl Clone for HtmlAreaElement {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for HtmlAreaElement {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for HtmlAreaElement {}

impl Handle for HtmlAreaElement {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for HtmlAreaElement {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "HTMLAreaElement"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
