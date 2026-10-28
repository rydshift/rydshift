// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `TextTrackCue`: [MDN](https://developer.mozilla.org/docs/Web/API/TextTrackCue).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "TextTrackCue"))]
pub struct TextTrackCue {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for TextTrackCue {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for TextTrackCue {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TextTrackCue {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TextTrackCue {}

impl Handle for TextTrackCue {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TextTrackCue {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TextTrackCue"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TextTrackCue {
    /// `TextTrackCue.track`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "track"))]
    pub fn track(&self) -> Option<TextTrack> {
        match self.absent {}
    }

    /// `TextTrackCue.id`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "id"))]
    pub fn id(&self) -> String {
        match self.absent {}
    }

    /// `TextTrackCue.id`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "id"))]
    pub fn set_id(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `TextTrackCue.startTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "startTime"))]
    pub fn start_time(&self) -> f64 {
        match self.absent {}
    }

    /// `TextTrackCue.startTime`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "startTime"))]
    pub fn set_start_time(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `TextTrackCue.endTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "endTime"))]
    pub fn end_time(&self) -> f64 {
        match self.absent {}
    }

    /// `TextTrackCue.endTime`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "endTime"))]
    pub fn set_end_time(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `TextTrackCue.pauseOnExit`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pauseOnExit"))]
    pub fn pause_on_exit(&self) -> bool {
        match self.absent {}
    }

    /// `TextTrackCue.pauseOnExit`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "pauseOnExit"))]
    pub fn set_pause_on_exit(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `TextTrackCue.onenter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onenter"))]
    pub fn onenter(&self) -> JsValue {
        match self.absent {}
    }
}

impl TextTrackCue {
    /// `TextTrackCue.onenter`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onenter"))]
    pub fn set_onenter(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `TextTrackCue.onexit`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onexit"))]
    pub fn onexit(&self) -> JsValue {
        match self.absent {}
    }

    /// `TextTrackCue.onexit`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onexit"))]
    pub fn set_onexit(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `TimeRanges`: [MDN](https://developer.mozilla.org/docs/Web/API/TimeRanges).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "TimeRanges"))]
pub struct TimeRanges {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for TimeRanges {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TimeRanges {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TimeRanges {}

impl Handle for TimeRanges {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TimeRanges {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "TimeRanges"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TimeRanges {
    /// `TimeRanges.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `TimeRanges.start`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "start", throws))]
    pub fn start(&self, index: u32) -> Result<f64, IndexSizeError> {
        let _ = index;
        match self.absent {}
    }

    /// `TimeRanges.end`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "end", throws))]
    pub fn end(&self, index: u32) -> Result<f64, IndexSizeError> {
        let _ = index;
        match self.absent {}
    }
}
