// What `mediacapture-streams` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `MediaTrackSupportedConstraints`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct MediaTrackSupportedConstraints {
    #[cfg_attr(rydshift, rydshift::host(member = "width"))]
    pub width: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "height"))]
    pub height: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "aspectRatio"))]
    pub aspect_ratio: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "frameRate"))]
    pub frame_rate: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "facingMode"))]
    pub facing_mode: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "resizeMode"))]
    pub resize_mode: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "sampleRate"))]
    pub sample_rate: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "sampleSize"))]
    pub sample_size: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "echoCancellation"))]
    pub echo_cancellation: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "autoGainControl"))]
    pub auto_gain_control: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "noiseSuppression"))]
    pub noise_suppression: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "latency"))]
    pub latency: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "channelCount"))]
    pub channel_count: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "deviceId"))]
    pub device_id: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "groupId"))]
    pub group_id: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "backgroundBlur"))]
    pub background_blur: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "whiteBalanceMode"))]
    pub white_balance_mode: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "exposureMode"))]
    pub exposure_mode: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "focusMode"))]
    pub focus_mode: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "pointsOfInterest"))]
    pub points_of_interest: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "exposureCompensation"))]
    pub exposure_compensation: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "exposureTime"))]
    pub exposure_time: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "colorTemperature"))]
    pub color_temperature: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "iso"))]
    pub iso: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "brightness"))]
    pub brightness: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "contrast"))]
    pub contrast: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "pan"))]
    pub pan: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "saturation"))]
    pub saturation: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "sharpness"))]
    pub sharpness: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "focusDistance"))]
    pub focus_distance: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "tilt"))]
    pub tilt: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "zoom"))]
    pub zoom: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "torch"))]
    pub torch: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "powerEfficient"))]
    pub power_efficient: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "powerEfficientPixelFormat"))]
    pub power_efficient_pixel_format: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "gestureReactions"))]
    pub gesture_reactions: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "faceFraming"))]
    pub face_framing: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "eyeGazeCorrection"))]
    pub eye_gaze_correction: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "voiceIsolation"))]
    pub voice_isolation: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "humanFaceDetectionMode"))]
    pub human_face_detection_mode: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "backgroundSegmentationMask"))]
    pub background_segmentation_mask: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "displaySurface"))]
    pub display_surface: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "logicalSurface"))]
    pub logical_surface: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cursor"))]
    pub cursor: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "restrictOwnAudio"))]
    pub restrict_own_audio: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "suppressLocalAudioPlayback"))]
    pub suppress_local_audio_playback: Option<bool>,
}

/// The dictionary `MediaStreamConstraints`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct MediaStreamConstraints {
    #[cfg_attr(rydshift, rydshift::host(member = "video"))]
    pub video: Option<BooleanOrMediaTrackConstraints>,
    #[cfg_attr(rydshift, rydshift::host(member = "audio"))]
    pub audio: Option<BooleanOrMediaTrackConstraints>,
    #[cfg_attr(rydshift, rydshift::host(member = "semantics"))]
    pub semantics: Option<GetUserMediaSemantics>,
    #[cfg_attr(rydshift, rydshift::host(member = "preferCurrentTab"))]
    pub prefer_current_tab: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "peerIdentity"))]
    pub peer_identity: Option<String>,
}

/// The enumeration `MediaDeviceKind`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MediaDeviceKind {
    #[cfg_attr(rydshift, rydshift::host(value = "audioinput"))]
    Audioinput,
    #[cfg_attr(rydshift, rydshift::host(value = "audiooutput"))]
    Audiooutput,
    #[cfg_attr(rydshift, rydshift::host(value = "videoinput"))]
    Videoinput,
}

/// The dictionary `ULongRange`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ULongRange {
    #[cfg_attr(rydshift, rydshift::host(member = "max"))]
    pub max: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "min"))]
    pub min: Option<u32>,
}

/// The dictionary `DoubleRange`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct DoubleRange {
    #[cfg_attr(rydshift, rydshift::host(member = "max"))]
    pub max: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "min"))]
    pub min: Option<f64>,
}

/// The dictionary `ConstrainULongRange`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ConstrainULongRange {
    #[cfg_attr(rydshift, rydshift::host(member = "max"))]
    pub max: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "min"))]
    pub min: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "exact"))]
    pub exact: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "ideal"))]
    pub ideal: Option<u32>,
}

/// The dictionary `ConstrainDoubleRange`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ConstrainDoubleRange {
    #[cfg_attr(rydshift, rydshift::host(member = "max"))]
    pub max: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "min"))]
    pub min: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "exact"))]
    pub exact: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "ideal"))]
    pub ideal: Option<f64>,
}

/// The dictionary `ConstrainDOMStringParameters`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ConstrainDomStringParameters {
    #[cfg_attr(rydshift, rydshift::host(member = "exact"))]
    pub exact: Option<StringOrStringSequence>,
    #[cfg_attr(rydshift, rydshift::host(member = "ideal"))]
    pub ideal: Option<StringOrStringSequence>,
}

/// The dictionary `ConstrainBooleanOrDOMStringParameters`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ConstrainBooleanOrDomStringParameters {
    #[cfg_attr(rydshift, rydshift::host(member = "exact"))]
    pub exact: Option<BooleanOrString>,
    #[cfg_attr(rydshift, rydshift::host(member = "ideal"))]
    pub ideal: Option<BooleanOrString>,
}

/// The dictionary `ConstrainBooleanParameters`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct ConstrainBooleanParameters {
    #[cfg_attr(rydshift, rydshift::host(member = "exact"))]
    pub exact: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "ideal"))]
    pub ideal: Option<bool>,
}
