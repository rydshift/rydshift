// What `mediasession` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `MediaMetadata`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaMetadata).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaMetadata`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "MediaMetadata"))]
pub struct MediaMetadata {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for MediaMetadata {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaMetadata {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaMetadata {}

impl Handle for MediaMetadata {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaMetadata {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "MediaMetadata"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MediaMetadata {
    /// `new MediaMetadata(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaMetadata.MediaMetadata`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "MediaMetadata", throws))]
    pub fn new(
        scope: &Window,
        feature: crate::web::sys::features::MediaMetadata,
    ) -> Result<MediaMetadata, TypeError> {
        let _ = feature;
        match scope.absent {}
    }

    /// `new MediaMetadata(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaMetadata.MediaMetadata`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "MediaMetadata", throws))]
    pub fn new_with_init(
        scope: &Window,
        feature: crate::web::sys::features::MediaMetadata,
        init: &MediaMetadataInit,
    ) -> Result<MediaMetadata, TypeError> {
        let _ = (feature, init);
        match scope.absent {}
    }

    /// `MediaMetadata.title`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaMetadata.title`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// `MediaMetadata.title`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaMetadata.title`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "title"))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `MediaMetadata.artist`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaMetadata.artist`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "artist"))]
    pub fn artist(&self) -> String {
        match self.absent {}
    }

    /// `MediaMetadata.artist`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaMetadata.artist`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "artist"))]
    pub fn set_artist(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `MediaMetadata.album`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaMetadata.album`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "album"))]
    pub fn album(&self) -> String {
        match self.absent {}
    }

    /// `MediaMetadata.album`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaMetadata.album`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "album"))]
    pub fn set_album(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `MediaMetadata.artwork`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaMetadata.artwork`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "artwork"))]
    pub fn artwork(&self) -> Vec<JsValue> {
        match self.absent {}
    }

    /// `MediaMetadata.artwork`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MediaMetadata.artwork`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "artwork"))]
    pub fn set_artwork(&self, value: &[JsValue]) {
        let _ = value;
        match self.absent {}
    }
}

impl MediaMetadata {
    /// `MediaMetadata.chapterInfo`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.MediaMetadata.chapterInfo`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "chapterInfo"))]
    pub fn chapter_info(
        &self,
        feature: crate::web::sys::features::MediaMetadataChapterInfo,
    ) -> Vec<ChapterInformation> {
        let _ = feature;
        match self.absent {}
    }
}
