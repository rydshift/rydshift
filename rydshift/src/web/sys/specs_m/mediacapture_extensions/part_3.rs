// What `mediacapture-extensions` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlUserMediaElement {
    /// `HTMLUserMediaElement.stream`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLUserMediaElement.stream`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "stream"))]
    pub fn stream(&self) -> Option<MediaStream> {
        match self.absent {}
    }

    /// `HTMLUserMediaElement.error`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLUserMediaElement.error`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "error"))]
    pub fn error(&self) -> Option<DomException> {
        match self.absent {}
    }

    /// `HTMLUserMediaElement.setConstraints`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLUserMediaElement.setConstraints`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setConstraints"))]
    pub fn set_constraints(&self) {
        match self.absent {}
    }

    /// `HTMLUserMediaElement.setConstraints`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLUserMediaElement.setConstraints`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "setConstraints"))]
    pub fn set_constraints_with_constraints(&self, constraints: &HtmlMediaStreamConstraints) {
        let _ = constraints;
        match self.absent {}
    }

    /// `HTMLUserMediaElement.onstream`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLUserMediaElement.stream_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onstream"))]
    pub fn onstream(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLUserMediaElement.onstream`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLUserMediaElement.stream_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onstream"))]
    pub fn set_onstream(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLUserMediaElement.onerror`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLUserMediaElement.error_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onerror"))]
    pub fn onerror(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLUserMediaElement.onerror`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLUserMediaElement.error_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onerror"))]
    pub fn set_onerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLUserMediaElement.oncancel`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLUserMediaElement.cancel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oncancel"))]
    pub fn oncancel(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLUserMediaElement.oncancel`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLUserMediaElement.cancel_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oncancel"))]
    pub fn set_oncancel(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl MediaStreamTrack {
    /// `MediaStreamTrack.stats`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.MediaStreamTrack.stats`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "stats"))]
    pub fn stats(
        &self,
        feature: crate::web::sys::features::MediaStreamTrackStats,
    ) -> Option<MediaStreamTrackAudioStatsOrMediaStreamTrackVideoStats> {
        let _ = feature;
        match self.absent {}
    }

    /// `MediaStreamTrack.onconfigurationchange`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.MediaStreamTrack.configurationchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onconfigurationchange"))]
    pub fn onconfigurationchange(
        &self,
        feature: crate::web::sys::features::MediaStreamTrackOnconfigurationchange,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `MediaStreamTrack.onconfigurationchange`, written.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.MediaStreamTrack.configurationchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onconfigurationchange"))]
    pub fn set_onconfigurationchange(
        &self,
        feature: crate::web::sys::features::MediaStreamTrackOnconfigurationchange,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// The dictionary `HTMLMediaStreamConstraints`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct HtmlMediaStreamConstraints {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "video"))]
    pub video: Option<MediaTrackConstraintSet>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "audio"))]
    pub audio: Option<MediaTrackConstraintSet>,
}

/// The dictionary `Segment`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct Segment {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "type"))]
    pub type_: SegmentType,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "id"))]
    pub id: i32,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "partOf"))]
    pub part_of: Option<i32>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "probability"))]
    pub probability: f32,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "centerPoint"))]
    pub center_point: Option<Point2D>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "boundingBox"))]
    pub bounding_box: Option<DomRectInit>,
}

/// The dictionary `BackgroundBlur`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct BackgroundBlur {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "enabled"))]
    pub enabled: bool,
}

/// The dictionary `MediaEffectInfo`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct MediaEffectInfo {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "enabled"))]
    pub enabled: bool,
}

/// The enumeration `SegmentType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SegmentType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "human-face"))]
    HumanFace,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "left-eye"))]
    LeftEye,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "right-eye"))]
    RightEye,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "eye"))]
    Eye,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "mouth"))]
    Mouth,
}

/// The enumeration `GetUserMediaSemantics`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum GetUserMediaSemantics {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "browser-chooses"))]
    BrowserChooses,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "user-chooses"))]
    UserChooses,
}
