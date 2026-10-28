// What `mediasession` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.mediaSession`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "mediaSession"))]
    pub fn media_session(&self) -> JsValue {
        match self.absent {}
    }
}

/// `MediaSession`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaSession).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSession`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MediaSession"))]
pub struct MediaSession {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for MediaSession {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaSession {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaSession {}

impl Handle for MediaSession {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaSession {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MediaSession"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MediaSession {
    /// `MediaSession.metadata`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSession.metadata`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "metadata"))]
    pub fn metadata(&self) -> Option<MediaMetadata> {
        match self.absent {}
    }

    /// `MediaSession.metadata`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSession.metadata`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "metadata", throws))]
    pub fn set_metadata(&self, value: Option<&MediaMetadata>) -> Result<(), JsError> {
        let _ = value;
        match self.absent {}
    }

    /// `MediaSession.playbackState`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSession.playbackState`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "playbackState"))]
    pub fn playback_state(&self) -> MediaSessionPlaybackState {
        match self.absent {}
    }

    /// `MediaSession.playbackState`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSession.playbackState`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "playbackState"))]
    pub fn set_playback_state(&self, value: MediaSessionPlaybackState) {
        let _ = value;
        match self.absent {}
    }

    /// `MediaSession.setActionHandler`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSession.setActionHandler`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setActionHandler"))]
    pub fn set_action_handler(&self, action: MediaSessionAction, handler: Option<&JsFunction>) {
        let _ = (action, handler);
        match self.absent {}
    }

    /// `MediaSession.setPositionState`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSession.setPositionState`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setPositionState"))]
    pub fn set_position_state(
        &self,
        feature: crate::web::sys::features::MediaSessionSetPositionState,
    ) {
        let _ = feature;
        match self.absent {}
    }

    /// `MediaSession.setPositionState`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaSession.setPositionState`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setPositionState"))]
    pub fn set_position_state_with_state(
        &self,
        feature: crate::web::sys::features::MediaSessionSetPositionState,
        state: &MediaPositionState,
    ) {
        let _ = (feature, state);
        match self.absent {}
    }

    /// `MediaSession.setMicrophoneActive`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.MediaSession.setMicrophoneActive`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "setMicrophoneActive", throws, promise)
    )]
    pub fn set_microphone_active(
        &self,
        feature: crate::web::sys::features::MediaSessionSetMicrophoneActive,
        active: bool,
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, active);
        match self.absent {}
    }

    /// `MediaSession.setCameraActive`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.MediaSession.setCameraActive`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "setCameraActive", throws, promise)
    )]
    pub fn set_camera_active(
        &self,
        feature: crate::web::sys::features::MediaSessionSetCameraActive,
        active: bool,
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, active);
        match self.absent {}
    }

    /// `MediaSession.setScreenshareActive`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.MediaSession.setScreenshareActive`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "setScreenshareActive", throws, promise)
    )]
    pub fn set_screenshare_active(
        &self,
        feature: crate::web::sys::features::MediaSessionSetScreenshareActive,
        active: bool,
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, active);
        match self.absent {}
    }
}
