// What `mediacapture-streams` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `MediaStreamTrack`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaStreamTrack).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MediaStreamTrack"))]
pub struct MediaStreamTrack {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for MediaStreamTrack {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for MediaStreamTrack {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaStreamTrack {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaStreamTrack {}

impl Handle for MediaStreamTrack {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaStreamTrack {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MediaStreamTrack"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MediaStreamTrack {
    /// `MediaStreamTrack.kind`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "kind"))]
    pub fn kind(&self) -> String {
        match self.absent {}
    }

    /// `MediaStreamTrack.id`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "id"))]
    pub fn id(&self) -> String {
        match self.absent {}
    }

    /// `MediaStreamTrack.label`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `MediaStreamTrack.enabled`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "enabled"))]
    pub fn enabled(&self) -> bool {
        match self.absent {}
    }

    /// `MediaStreamTrack.enabled`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "enabled"))]
    pub fn set_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `MediaStreamTrack.muted`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.MediaStreamTrack.muted`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "muted"))]
    pub fn muted(&self, feature: crate::web::sys::features::MediaStreamTrackMuted) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `MediaStreamTrack.onmute`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmute"))]
    pub fn onmute(&self) -> JsValue {
        match self.absent {}
    }

    /// `MediaStreamTrack.onmute`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmute"))]
    pub fn set_onmute(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MediaStreamTrack.onunmute`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onunmute"))]
    pub fn onunmute(&self) -> JsValue {
        match self.absent {}
    }

    /// `MediaStreamTrack.onunmute`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onunmute"))]
    pub fn set_onunmute(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl MediaStreamTrack {
    /// `MediaStreamTrack.readyState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "readyState"))]
    pub fn ready_state(&self) -> MediaStreamTrackState {
        match self.absent {}
    }

    /// `MediaStreamTrack.onended`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onended"))]
    pub fn onended(&self) -> JsValue {
        match self.absent {}
    }

    /// `MediaStreamTrack.onended`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onended"))]
    pub fn set_onended(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MediaStreamTrack.clone`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clone"))]
    pub fn clone_media_stream_track(&self) -> MediaStreamTrack {
        match self.absent {}
    }

    /// `MediaStreamTrack.stop`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "stop"))]
    pub fn stop(&self) {
        match self.absent {}
    }

    /// `MediaStreamTrack.getCapabilities`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaStreamTrack.getCapabilities`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getCapabilities"))]
    pub fn get_capabilities(
        &self,
        feature: crate::web::sys::features::MediaStreamTrackGetCapabilities,
    ) -> MediaTrackCapabilities {
        let _ = feature;
        match self.absent {}
    }

    /// `MediaStreamTrack.getConstraints`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getConstraints"))]
    pub fn get_constraints(&self) -> MediaTrackConstraints {
        match self.absent {}
    }

    /// `MediaStreamTrack.getSettings`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getSettings"))]
    pub fn get_settings(&self) -> MediaTrackSettings {
        match self.absent {}
    }

    /// `MediaStreamTrack.applyConstraints`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "applyConstraints", throws, promise)
    )]
    pub fn apply_constraints(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `MediaStreamTrack.applyConstraints`.
    /// Baseline widely available.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "applyConstraints", throws, promise)
    )]
    pub fn apply_constraints_with_constraints(
        &self,
        constraints: &MediaTrackConstraints,
    ) -> Promised<Result<(), JsError>> {
        let _ = constraints;
        match self.absent {}
    }
}
