// What `mediacapture-streams` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `MediaTrackSupportedConstraints`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct MediaTrackSupportedConstraints {
    #[cfg_attr(rydshift, rydshift::web(member = "width"))]
    pub width: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "height"))]
    pub height: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "aspectRatio"))]
    pub aspect_ratio: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "frameRate"))]
    pub frame_rate: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "facingMode"))]
    pub facing_mode: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "resizeMode"))]
    pub resize_mode: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "sampleRate"))]
    pub sample_rate: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "sampleSize"))]
    pub sample_size: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "echoCancellation"))]
    pub echo_cancellation: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "autoGainControl"))]
    pub auto_gain_control: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "noiseSuppression"))]
    pub noise_suppression: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "latency"))]
    pub latency: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "channelCount"))]
    pub channel_count: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "deviceId"))]
    pub device_id: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "groupId"))]
    pub group_id: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "backgroundBlur"))]
    pub background_blur: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "whiteBalanceMode"))]
    pub white_balance_mode: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "exposureMode"))]
    pub exposure_mode: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "focusMode"))]
    pub focus_mode: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "pointsOfInterest"))]
    pub points_of_interest: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "exposureCompensation"))]
    pub exposure_compensation: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "exposureTime"))]
    pub exposure_time: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "colorTemperature"))]
    pub color_temperature: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "iso"))]
    pub iso: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "brightness"))]
    pub brightness: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "contrast"))]
    pub contrast: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "pan"))]
    pub pan: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "saturation"))]
    pub saturation: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "sharpness"))]
    pub sharpness: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "focusDistance"))]
    pub focus_distance: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "tilt"))]
    pub tilt: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "zoom"))]
    pub zoom: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "torch"))]
    pub torch: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "powerEfficient"))]
    pub power_efficient: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "powerEfficientPixelFormat"))]
    pub power_efficient_pixel_format: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "gestureReactions"))]
    pub gesture_reactions: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "faceFraming"))]
    pub face_framing: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "eyeGazeCorrection"))]
    pub eye_gaze_correction: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "voiceIsolation"))]
    pub voice_isolation: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "humanFaceDetectionMode"))]
    pub human_face_detection_mode: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "backgroundSegmentationMask"))]
    pub background_segmentation_mask: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "displaySurface"))]
    pub display_surface: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "logicalSurface"))]
    pub logical_surface: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "cursor"))]
    pub cursor: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "restrictOwnAudio"))]
    pub restrict_own_audio: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "suppressLocalAudioPlayback"))]
    pub suppress_local_audio_playback: Option<bool>,
}

/// The dictionary `MediaStreamConstraints`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct MediaStreamConstraints {
    #[cfg_attr(rydshift, rydshift::web(member = "video"))]
    pub video: Option<BooleanOrMediaTrackConstraints>,
    #[cfg_attr(rydshift, rydshift::web(member = "audio"))]
    pub audio: Option<BooleanOrMediaTrackConstraints>,
    #[cfg_attr(rydshift, rydshift::web(member = "semantics"))]
    pub semantics: Option<GetUserMediaSemantics>,
    #[cfg_attr(rydshift, rydshift::web(member = "preferCurrentTab"))]
    pub prefer_current_tab: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "peerIdentity"))]
    pub peer_identity: Option<String>,
}

/// The enumeration `MediaDeviceKind`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MediaDeviceKind {
    #[cfg_attr(rydshift, rydshift::web(value = "audioinput"))]
    Audioinput,
    #[cfg_attr(rydshift, rydshift::web(value = "audiooutput"))]
    Audiooutput,
    #[cfg_attr(rydshift, rydshift::web(value = "videoinput"))]
    Videoinput,
}

/// The dictionary `ULongRange`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct ULongRange {
    #[cfg_attr(rydshift, rydshift::web(member = "max"))]
    pub max: Option<u32>,
    #[cfg_attr(rydshift, rydshift::web(member = "min"))]
    pub min: Option<u32>,
}

/// The dictionary `DoubleRange`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct DoubleRange {
    #[cfg_attr(rydshift, rydshift::web(member = "max"))]
    pub max: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "min"))]
    pub min: Option<f64>,
}

/// The dictionary `ConstrainULongRange`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct ConstrainULongRange {
    #[cfg_attr(rydshift, rydshift::web(member = "max"))]
    pub max: Option<u32>,
    #[cfg_attr(rydshift, rydshift::web(member = "min"))]
    pub min: Option<u32>,
    #[cfg_attr(rydshift, rydshift::web(member = "exact"))]
    pub exact: Option<u32>,
    #[cfg_attr(rydshift, rydshift::web(member = "ideal"))]
    pub ideal: Option<u32>,
}

/// The dictionary `ConstrainDoubleRange`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct ConstrainDoubleRange {
    #[cfg_attr(rydshift, rydshift::web(member = "max"))]
    pub max: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "min"))]
    pub min: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "exact"))]
    pub exact: Option<f64>,
    #[cfg_attr(rydshift, rydshift::web(member = "ideal"))]
    pub ideal: Option<f64>,
}

/// The dictionary `ConstrainDOMStringParameters`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct ConstrainDomStringParameters {
    #[cfg_attr(rydshift, rydshift::web(member = "exact"))]
    pub exact: Option<StringOrStringSequence>,
    #[cfg_attr(rydshift, rydshift::web(member = "ideal"))]
    pub ideal: Option<StringOrStringSequence>,
}

/// The dictionary `ConstrainBooleanOrDOMStringParameters`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct ConstrainBooleanOrDomStringParameters {
    #[cfg_attr(rydshift, rydshift::web(member = "exact"))]
    pub exact: Option<BooleanOrString>,
    #[cfg_attr(rydshift, rydshift::web(member = "ideal"))]
    pub ideal: Option<BooleanOrString>,
}

/// The dictionary `ConstrainBooleanParameters`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct ConstrainBooleanParameters {
    #[cfg_attr(rydshift, rydshift::web(member = "exact"))]
    pub exact: Option<bool>,
    #[cfg_attr(rydshift, rydshift::web(member = "ideal"))]
    pub ideal: Option<bool>,
}
