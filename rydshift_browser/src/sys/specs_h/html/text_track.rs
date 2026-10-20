// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `TextTrack`: [MDN](https://developer.mozilla.org/docs/Web/API/TextTrack).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "TextTrack"))]
pub struct TextTrack {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for TextTrack {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for TextTrack {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TextTrack {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TextTrack {}

impl Handle for TextTrack {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TextTrack {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "TextTrack"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TextTrack {
    /// `TextTrack.kind`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "kind"))]
    pub fn kind(&self) -> TextTrackKind {
        match self.absent {}
    }

    /// `TextTrack.label`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `TextTrack.language`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "language"))]
    pub fn language(&self) -> String {
        match self.absent {}
    }

    /// `TextTrack.id`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "id"))]
    pub fn id(&self) -> String {
        match self.absent {}
    }

    /// `TextTrack.inBandMetadataTrackDispatchType`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.TextTrack.inBandMetadataTrackDispatchType`).
    #[cfg_attr(rydshift, rydshift::host(getter = "inBandMetadataTrackDispatchType"))]
    pub fn in_band_metadata_track_dispatch_type(
        &self,
        feature: crate::features::TextTrackInBandMetadataTrackDispatchType,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `TextTrack.mode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "mode"))]
    pub fn mode(&self) -> TextTrackMode {
        match self.absent {}
    }

    /// `TextTrack.mode`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "mode"))]
    pub fn set_mode(&self, value: TextTrackMode) {
        let _ = value;
        match self.absent {}
    }

    /// `TextTrack.cues`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "cues"))]
    pub fn cues(&self) -> Option<TextTrackCueList> {
        match self.absent {}
    }

    /// `TextTrack.activeCues`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "activeCues"))]
    pub fn active_cues(&self) -> Option<TextTrackCueList> {
        match self.absent {}
    }

    /// `TextTrack.addCue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "addCue", throws))]
    pub fn add_cue(&self, cue: &TextTrackCue) -> Result<(), InvalidStateError> {
        let _ = cue;
        match self.absent {}
    }
}

impl TextTrack {
    /// `TextTrack.removeCue`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "removeCue", throws))]
    pub fn remove_cue(&self, cue: &TextTrackCue) -> Result<(), NotFoundError> {
        let _ = cue;
        match self.absent {}
    }

    /// `TextTrack.oncuechange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "oncuechange"))]
    pub fn oncuechange(&self) -> JsValue {
        match self.absent {}
    }

    /// `TextTrack.oncuechange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "oncuechange"))]
    pub fn set_oncuechange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

/// `TextTrackCueList`: [MDN](https://developer.mozilla.org/docs/Web/API/TextTrackCueList).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "TextTrackCueList"))]
pub struct TextTrackCueList {
    pub(in crate::sys) absent: Absent,
}

impl Clone for TextTrackCueList {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for TextTrackCueList {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for TextTrackCueList {}

impl Handle for TextTrackCueList {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for TextTrackCueList {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "TextTrackCueList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl TextTrackCueList {
    /// `TextTrackCueList.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `TextTrackCueList.getCueById`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "getCueById"))]
    pub fn get_cue_by_id(&self, id: &str) -> Option<TextTrackCue> {
        let _ = id;
        match self.absent {}
    }
}
