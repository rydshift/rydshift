// What `mediasession` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `ChapterInformation`: [MDN](https://developer.mozilla.org/docs/Web/API/ChapterInformation).
/// Shipped by Blink, not by every engine (browser-compat-data `api.ChapterInformation`).
#[cfg_attr(rydshift, rydshift::web(interface = "ChapterInformation"))]
pub struct ChapterInformation {
    pub(in crate::sys) absent: Absent,
}

impl Clone for ChapterInformation {
    #[cfg_attr(rydshift, rydshift::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ChapterInformation {
    #[cfg_attr(rydshift, rydshift::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ChapterInformation {}

impl Handle for ChapterInformation {
    #[cfg_attr(rydshift, rydshift::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ChapterInformation {
    #[cfg_attr(rydshift, rydshift::web(instance_of = "ChapterInformation"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ChapterInformation {
    /// `ChapterInformation.title`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ChapterInformation.title`).
    #[cfg_attr(rydshift, rydshift::web(getter = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// `ChapterInformation.startTime`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ChapterInformation.startTime`).
    #[cfg_attr(rydshift, rydshift::web(getter = "startTime"))]
    pub fn start_time(&self) -> f64 {
        match self.absent {}
    }

    /// `ChapterInformation.artwork`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ChapterInformation.artwork`).
    #[cfg_attr(rydshift, rydshift::web(getter = "artwork"))]
    pub fn artwork(&self) -> Vec<MediaImage> {
        match self.absent {}
    }
}

/// The enumeration `MediaSessionPlaybackState`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MediaSessionPlaybackState {
    #[cfg_attr(rydshift, rydshift::web(value = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift::web(value = "paused"))]
    Paused,
    #[cfg_attr(rydshift, rydshift::web(value = "playing"))]
    Playing,
}

/// The enumeration `MediaSessionAction`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MediaSessionAction {
    #[cfg_attr(rydshift, rydshift::web(value = "play"))]
    Play,
    #[cfg_attr(rydshift, rydshift::web(value = "pause"))]
    Pause,
    #[cfg_attr(rydshift, rydshift::web(value = "seekbackward"))]
    Seekbackward,
    #[cfg_attr(rydshift, rydshift::web(value = "seekforward"))]
    Seekforward,
    #[cfg_attr(rydshift, rydshift::web(value = "previoustrack"))]
    Previoustrack,
    #[cfg_attr(rydshift, rydshift::web(value = "nexttrack"))]
    Nexttrack,
    #[cfg_attr(rydshift, rydshift::web(value = "skipad"))]
    Skipad,
    #[cfg_attr(rydshift, rydshift::web(value = "stop"))]
    Stop,
    #[cfg_attr(rydshift, rydshift::web(value = "seekto"))]
    Seekto,
    #[cfg_attr(rydshift, rydshift::web(value = "togglemicrophone"))]
    Togglemicrophone,
    #[cfg_attr(rydshift, rydshift::web(value = "togglecamera"))]
    Togglecamera,
    #[cfg_attr(rydshift, rydshift::web(value = "togglescreenshare"))]
    Togglescreenshare,
    #[cfg_attr(rydshift, rydshift::web(value = "hangup"))]
    Hangup,
    #[cfg_attr(rydshift, rydshift::web(value = "previousslide"))]
    Previousslide,
    #[cfg_attr(rydshift, rydshift::web(value = "nextslide"))]
    Nextslide,
    #[cfg_attr(rydshift, rydshift::web(value = "enterpictureinpicture"))]
    Enterpictureinpicture,
    #[cfg_attr(rydshift, rydshift::web(value = "voiceactivity"))]
    Voiceactivity,
}

/// The dictionary `MediaPositionState`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct MediaPositionState {
    #[cfg_attr(rydshift, rydshift::web(member = "duration"))]
    pub duration: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "playbackRate"))]
    pub playback_rate: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "position"))]
    pub position: Option<f64>,
}

/// The dictionary `MediaMetadataInit`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct MediaMetadataInit {
    #[cfg_attr(rydshift, rydshift::web(member = "title"))]
    pub title: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "artist"))]
    pub artist: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "album"))]
    pub album: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "artwork"))]
    pub artwork: Option<Vec<MediaImage>>,
    #[cfg_attr(rydshift, rydshift::web(member = "chapterInfo"))]
    pub chapter_info: Option<Vec<ChapterInformationInit>>,
}

/// The dictionary `MediaImage`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct MediaImage {
    #[cfg_attr(rydshift, rydshift::web(member = "src"))]
    pub src: String,
    #[cfg_attr(rydshift, rydshift::web(member = "sizes"))]
    pub sizes: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "type"))]
    pub type_: Option<String>,
}

/// The dictionary `ChapterInformationInit`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct ChapterInformationInit {
    #[cfg_attr(rydshift, rydshift::web(member = "title"))]
    pub title: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "startTime"))]
    pub start_time: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "artwork"))]
    pub artwork: Option<Vec<MediaImage>>,
}
