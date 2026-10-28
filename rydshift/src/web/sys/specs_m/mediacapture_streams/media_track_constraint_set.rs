// What `mediacapture-streams` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `MediaTrackConstraintSet`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct MediaTrackConstraintSet {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "width"))]
    pub width: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "height"))]
    pub height: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "aspectRatio"))]
    pub aspect_ratio: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "frameRate"))]
    pub frame_rate: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "facingMode"))]
    pub facing_mode: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "resizeMode"))]
    pub resize_mode: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sampleRate"))]
    pub sample_rate: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sampleSize"))]
    pub sample_size: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "echoCancellation"))]
    pub echo_cancellation: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "autoGainControl"))]
    pub auto_gain_control: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "noiseSuppression"))]
    pub noise_suppression: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "latency"))]
    pub latency: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelCount"))]
    pub channel_count: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "deviceId"))]
    pub device_id: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "groupId"))]
    pub group_id: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "backgroundBlur"))]
    pub background_blur: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "whiteBalanceMode"))]
    pub white_balance_mode: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "exposureMode"))]
    pub exposure_mode: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "focusMode"))]
    pub focus_mode: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "pointsOfInterest"))]
    pub points_of_interest: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "exposureCompensation"))]
    pub exposure_compensation: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "exposureTime"))]
    pub exposure_time: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "colorTemperature"))]
    pub color_temperature: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "iso"))]
    pub iso: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "brightness"))]
    pub brightness: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "contrast"))]
    pub contrast: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "saturation"))]
    pub saturation: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sharpness"))]
    pub sharpness: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "focusDistance"))]
    pub focus_distance: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "pan"))]
    pub pan: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "tilt"))]
    pub tilt: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "zoom"))]
    pub zoom: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "torch"))]
    pub torch: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "gestureReactions"))]
    pub gesture_reactions: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "faceFraming"))]
    pub face_framing: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "eyeGazeCorrection"))]
    pub eye_gaze_correction: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "voiceIsolation"))]
    pub voice_isolation: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "humanFaceDetectionMode"))]
    pub human_face_detection_mode: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "backgroundSegmentationMask"))]
    pub background_segmentation_mask: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "displaySurface"))]
    pub display_surface: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "logicalSurface"))]
    pub logical_surface: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cursor"))]
    pub cursor: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "restrictOwnAudio"))]
    pub restrict_own_audio: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "suppressLocalAudioPlayback"))]
    pub suppress_local_audio_playback: Option<JsValue>,
}

/// The enumeration `MediaStreamTrackState`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MediaStreamTrackState {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "live"))]
    Live,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "ended"))]
    Ended,
}

/// The dictionary `MediaTrackCapabilities`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct MediaTrackCapabilities {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "width"))]
    pub width: Option<ULongRange>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "height"))]
    pub height: Option<ULongRange>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "aspectRatio"))]
    pub aspect_ratio: Option<DoubleRange>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "frameRate"))]
    pub frame_rate: Option<DoubleRange>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "facingMode"))]
    pub facing_mode: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "resizeMode"))]
    pub resize_mode: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sampleRate"))]
    pub sample_rate: Option<ULongRange>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sampleSize"))]
    pub sample_size: Option<ULongRange>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "echoCancellation"))]
    pub echo_cancellation: Option<Vec<BooleanOrString>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "autoGainControl"))]
    pub auto_gain_control: Option<Vec<bool>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "noiseSuppression"))]
    pub noise_suppression: Option<Vec<bool>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "latency"))]
    pub latency: Option<DoubleRange>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "channelCount"))]
    pub channel_count: Option<ULongRange>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "deviceId"))]
    pub device_id: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "groupId"))]
    pub group_id: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "backgroundBlur"))]
    pub background_blur: Option<Vec<bool>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "whiteBalanceMode"))]
    pub white_balance_mode: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "exposureMode"))]
    pub exposure_mode: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "focusMode"))]
    pub focus_mode: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "exposureCompensation"))]
    pub exposure_compensation: Option<MediaSettingsRange>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "exposureTime"))]
    pub exposure_time: Option<MediaSettingsRange>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "colorTemperature"))]
    pub color_temperature: Option<MediaSettingsRange>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "iso"))]
    pub iso: Option<MediaSettingsRange>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "brightness"))]
    pub brightness: Option<MediaSettingsRange>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "contrast"))]
    pub contrast: Option<MediaSettingsRange>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "saturation"))]
    pub saturation: Option<MediaSettingsRange>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "sharpness"))]
    pub sharpness: Option<MediaSettingsRange>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "focusDistance"))]
    pub focus_distance: Option<MediaSettingsRange>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "pan"))]
    pub pan: Option<MediaSettingsRange>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "tilt"))]
    pub tilt: Option<MediaSettingsRange>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "zoom"))]
    pub zoom: Option<MediaSettingsRange>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "torch"))]
    pub torch: Option<Vec<bool>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "powerEfficient"))]
    pub power_efficient: Option<Vec<bool>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "powerEfficientPixelFormat"))]
    pub power_efficient_pixel_format: Option<Vec<bool>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "gestureReactions"))]
    pub gesture_reactions: Option<Vec<bool>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "faceFraming"))]
    pub face_framing: Option<Vec<bool>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "eyeGazeCorrection"))]
    pub eye_gaze_correction: Option<Vec<bool>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "voiceIsolation"))]
    pub voice_isolation: Option<Vec<bool>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "humanFaceDetectionMode"))]
    pub human_face_detection_mode: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "backgroundSegmentationMask"))]
    pub background_segmentation_mask: Option<Vec<bool>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "displaySurface"))]
    pub display_surface: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "logicalSurface"))]
    pub logical_surface: Option<bool>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cursor"))]
    pub cursor: Option<Vec<String>>,
}
