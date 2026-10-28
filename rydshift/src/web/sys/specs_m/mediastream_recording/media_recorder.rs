// What `mediastream-recording` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `MediaRecorder`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaRecorder).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MediaRecorder"))]
pub struct MediaRecorder {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for MediaRecorder {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for MediaRecorder {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaRecorder {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaRecorder {}

impl Handle for MediaRecorder {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaRecorder {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MediaRecorder"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MediaRecorder {
    /// `new MediaRecorder(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "MediaRecorder", throws))]
    pub fn new(scope: &Window, stream: &MediaStream) -> Result<MediaRecorder, NotSupportedError> {
        let _ = stream;
        match scope.absent {}
    }

    /// `new MediaRecorder(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "MediaRecorder", throws))]
    pub fn new_with_options(
        scope: &Window,
        stream: &MediaStream,
        options: &MediaRecorderOptions,
    ) -> Result<MediaRecorder, NotSupportedError> {
        let _ = (stream, options);
        match scope.absent {}
    }

    /// `MediaRecorder.stream`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "stream"))]
    pub fn stream(&self) -> MediaStream {
        match self.absent {}
    }

    /// `MediaRecorder.mimeType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "mimeType"))]
    pub fn mime_type(&self) -> String {
        match self.absent {}
    }

    /// `MediaRecorder.state`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "state"))]
    pub fn state(&self) -> RecordingState {
        match self.absent {}
    }

    /// `MediaRecorder.onstart`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onstart"))]
    pub fn onstart(&self) -> JsValue {
        match self.absent {}
    }

    /// `MediaRecorder.onstart`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onstart"))]
    pub fn set_onstart(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MediaRecorder.onstop`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onstop"))]
    pub fn onstop(&self) -> JsValue {
        match self.absent {}
    }

    /// `MediaRecorder.onstop`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onstop"))]
    pub fn set_onstop(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MediaRecorder.ondataavailable`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ondataavailable"))]
    pub fn ondataavailable(&self) -> JsValue {
        match self.absent {}
    }
}
