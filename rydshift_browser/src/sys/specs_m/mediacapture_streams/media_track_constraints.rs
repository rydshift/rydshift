// What `mediacapture-streams` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The dictionary `MediaTrackConstraints`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct MediaTrackConstraints {
    #[cfg_attr(rydshift, rydshift::host(member = "width"))]
    pub width: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "height"))]
    pub height: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "aspectRatio"))]
    pub aspect_ratio: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "frameRate"))]
    pub frame_rate: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "facingMode"))]
    pub facing_mode: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "resizeMode"))]
    pub resize_mode: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "sampleRate"))]
    pub sample_rate: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "sampleSize"))]
    pub sample_size: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "echoCancellation"))]
    pub echo_cancellation: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "autoGainControl"))]
    pub auto_gain_control: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "noiseSuppression"))]
    pub noise_suppression: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "latency"))]
    pub latency: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "channelCount"))]
    pub channel_count: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "deviceId"))]
    pub device_id: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "groupId"))]
    pub group_id: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "backgroundBlur"))]
    pub background_blur: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "whiteBalanceMode"))]
    pub white_balance_mode: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "exposureMode"))]
    pub exposure_mode: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "focusMode"))]
    pub focus_mode: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "pointsOfInterest"))]
    pub points_of_interest: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "exposureCompensation"))]
    pub exposure_compensation: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "exposureTime"))]
    pub exposure_time: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "colorTemperature"))]
    pub color_temperature: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "iso"))]
    pub iso: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "brightness"))]
    pub brightness: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "contrast"))]
    pub contrast: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "saturation"))]
    pub saturation: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "sharpness"))]
    pub sharpness: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "focusDistance"))]
    pub focus_distance: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "pan"))]
    pub pan: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "tilt"))]
    pub tilt: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "zoom"))]
    pub zoom: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "torch"))]
    pub torch: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "gestureReactions"))]
    pub gesture_reactions: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "faceFraming"))]
    pub face_framing: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "eyeGazeCorrection"))]
    pub eye_gaze_correction: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "voiceIsolation"))]
    pub voice_isolation: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "humanFaceDetectionMode"))]
    pub human_face_detection_mode: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "backgroundSegmentationMask"))]
    pub background_segmentation_mask: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "displaySurface"))]
    pub display_surface: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "logicalSurface"))]
    pub logical_surface: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "cursor"))]
    pub cursor: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "restrictOwnAudio"))]
    pub restrict_own_audio: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "suppressLocalAudioPlayback"))]
    pub suppress_local_audio_playback: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "advanced"))]
    pub advanced: Option<Vec<MediaTrackConstraintSet>>,
}

/// The dictionary `MediaTrackSettings`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct MediaTrackSettings {
    #[cfg_attr(rydshift, rydshift::host(member = "width"))]
    pub width: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "height"))]
    pub height: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "aspectRatio"))]
    pub aspect_ratio: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "frameRate"))]
    pub frame_rate: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "facingMode"))]
    pub facing_mode: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "resizeMode"))]
    pub resize_mode: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "sampleRate"))]
    pub sample_rate: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "sampleSize"))]
    pub sample_size: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "echoCancellation"))]
    pub echo_cancellation: Option<BooleanOrString>,
    #[cfg_attr(rydshift, rydshift::host(member = "autoGainControl"))]
    pub auto_gain_control: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "noiseSuppression"))]
    pub noise_suppression: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "latency"))]
    pub latency: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "channelCount"))]
    pub channel_count: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "deviceId"))]
    pub device_id: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "groupId"))]
    pub group_id: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "backgroundBlur"))]
    pub background_blur: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "whiteBalanceMode"))]
    pub white_balance_mode: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "exposureMode"))]
    pub exposure_mode: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "focusMode"))]
    pub focus_mode: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "pointsOfInterest"))]
    pub points_of_interest: Option<Vec<Point2D>>,
    #[cfg_attr(rydshift, rydshift::host(member = "exposureCompensation"))]
    pub exposure_compensation: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "exposureTime"))]
    pub exposure_time: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "colorTemperature"))]
    pub color_temperature: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "iso"))]
    pub iso: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "brightness"))]
    pub brightness: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "contrast"))]
    pub contrast: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "saturation"))]
    pub saturation: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "sharpness"))]
    pub sharpness: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "focusDistance"))]
    pub focus_distance: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "pan"))]
    pub pan: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "tilt"))]
    pub tilt: Option<f64>,
    #[cfg_attr(rydshift, rydshift::host(member = "zoom"))]
    pub zoom: Option<f64>,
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
    pub human_face_detection_mode: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "backgroundSegmentationMask"))]
    pub background_segmentation_mask: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "displaySurface"))]
    pub display_surface: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "logicalSurface"))]
    pub logical_surface: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cursor"))]
    pub cursor: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "restrictOwnAudio"))]
    pub restrict_own_audio: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "suppressLocalAudioPlayback"))]
    pub suppress_local_audio_playback: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "screenPixelRatio"))]
    pub screen_pixel_ratio: Option<f64>,
}

/// The dictionary `MediaStreamTrackEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct MediaStreamTrackEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "track"))]
    pub track: MediaStreamTrack,
}
