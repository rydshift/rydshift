// What `media-source` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl MediaSource {
    /// `MediaSource.onsourceended`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource.sourceended_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onsourceended"))]
    pub fn set_onsourceended(
        &self,
        feature: crate::web::sys::features::MediaSourceOnsourceended,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `MediaSource.onsourceclose`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource.sourceclose_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onsourceclose"))]
    pub fn onsourceclose(
        &self,
        feature: crate::web::sys::features::MediaSourceOnsourceclose,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `MediaSource.onsourceclose`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource.sourceclose_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onsourceclose"))]
    pub fn set_onsourceclose(
        &self,
        feature: crate::web::sys::features::MediaSourceOnsourceclose,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `MediaSource.canConstructInDedicatedWorker`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.MediaSource.canConstructInDedicatedWorker_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_getter = "MediaSource.canConstructInDedicatedWorker")
    )]
    pub fn can_construct_in_dedicated_worker(
        scope: &Global,
        feature: crate::web::sys::features::MediaSourceCanConstructInDedicatedWorker,
    ) -> bool {
        let _ = feature;
        match scope.absent {}
    }

    /// `MediaSource.addSourceBuffer`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource.addSourceBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "addSourceBuffer", throws))]
    pub fn add_source_buffer(&self, type_: &str) -> Result<EventTarget, JsError> {
        let _ = type_;
        match self.absent {}
    }

    /// `MediaSource.removeSourceBuffer`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource.removeSourceBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "removeSourceBuffer", throws))]
    pub fn remove_source_buffer(&self, source_buffer: &SourceBuffer) -> Result<(), JsError> {
        let _ = source_buffer;
        match self.absent {}
    }

    /// `MediaSource.endOfStream`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource.endOfStream`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "endOfStream", throws))]
    pub fn end_of_stream(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `MediaSource.endOfStream`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource.endOfStream`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "endOfStream", throws))]
    pub fn end_of_stream_with_error(&self, error: EndOfStreamError) -> Result<(), JsError> {
        let _ = error;
        match self.absent {}
    }

    /// `MediaSource.setLiveSeekableRange`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource.setLiveSeekableRange`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setLiveSeekableRange", throws))]
    pub fn set_live_seekable_range(
        &self,
        feature: crate::web::sys::features::MediaSourceSetLiveSeekableRange,
        start: f64,
        end: f64,
    ) -> Result<(), JsError> {
        let _ = (feature, start, end);
        match self.absent {}
    }

    /// `MediaSource.clearLiveSeekableRange`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource.clearLiveSeekableRange`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "clearLiveSeekableRange", throws)
    )]
    pub fn clear_live_seekable_range(
        &self,
        feature: crate::web::sys::features::MediaSourceClearLiveSeekableRange,
    ) -> Result<(), JsError> {
        let _ = feature;
        match self.absent {}
    }
}

impl MediaSource {
    /// `MediaSource.isTypeSupported`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource.isTypeSupported_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "MediaSource.isTypeSupported")
    )]
    pub fn is_type_supported(
        scope: &Global,
        feature: crate::web::sys::features::MediaSource,
        type_: &str,
    ) -> bool {
        let _ = (feature, type_);
        match scope.absent {}
    }
}

/// `MediaSourceHandle`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaSourceHandle).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.MediaSourceHandle`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MediaSourceHandle"))]
pub struct MediaSourceHandle {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for MediaSourceHandle {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaSourceHandle {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaSourceHandle {}

impl Handle for MediaSourceHandle {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaSourceHandle {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MediaSourceHandle"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
