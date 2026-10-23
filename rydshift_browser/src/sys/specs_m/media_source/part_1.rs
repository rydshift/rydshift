// What `media-source` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl MediaSource {
    /// `new MediaSource(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource.MediaSource`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "MediaSource", throws))]
    pub fn new(
        scope: &Global,
        feature: crate::features::MediaSource,
    ) -> Result<MediaSource, JsError> {
        let _ = feature;
        match scope.absent {}
    }

    /// `MediaSource.handle`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.MediaSource.handle`).
    #[cfg_attr(rydshift, rydshift::host(getter = "handle"))]
    pub fn handle(&self, feature: crate::features::MediaSourceHandle) -> MediaSourceHandle {
        let _ = feature;
        match self.absent {}
    }

    /// `MediaSource.sourceBuffers`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource.sourceBuffers`).
    #[cfg_attr(rydshift, rydshift::host(getter = "sourceBuffers"))]
    pub fn source_buffers(&self) -> SourceBufferList {
        match self.absent {}
    }

    /// `MediaSource.activeSourceBuffers`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource.activeSourceBuffers`).
    #[cfg_attr(rydshift, rydshift::host(getter = "activeSourceBuffers"))]
    pub fn active_source_buffers(&self) -> SourceBufferList {
        match self.absent {}
    }

    /// `MediaSource.readyState`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource.readyState`).
    #[cfg_attr(rydshift, rydshift::host(getter = "readyState"))]
    pub fn ready_state(&self, feature: crate::features::MediaSourceReadyState) -> ReadyState {
        let _ = feature;
        match self.absent {}
    }

    /// `MediaSource.duration`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource.duration`).
    #[cfg_attr(rydshift, rydshift::host(getter = "duration"))]
    pub fn duration(&self) -> f64 {
        match self.absent {}
    }

    /// `MediaSource.duration`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource.duration`).
    #[cfg_attr(rydshift, rydshift::host(setter = "duration"))]
    pub fn set_duration(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `MediaSource.onsourceopen`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource.sourceopen_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onsourceopen"))]
    pub fn onsourceopen(&self, feature: crate::features::MediaSourceOnsourceopen) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `MediaSource.onsourceopen`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource.sourceopen_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onsourceopen"))]
    pub fn set_onsourceopen(
        &self,
        feature: crate::features::MediaSourceOnsourceopen,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `MediaSource.onsourceended`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSource.sourceended_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onsourceended"))]
    pub fn onsourceended(&self, feature: crate::features::MediaSourceOnsourceended) -> JsValue {
        let _ = feature;
        match self.absent {}
    }
}
