// What `media-capabilities` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `MediaCapabilities`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaCapabilities).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "MediaCapabilities"))]
pub struct MediaCapabilities {
    pub(in crate::sys) absent: Absent,
}

impl Clone for MediaCapabilities {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaCapabilities {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaCapabilities {}

impl Handle for MediaCapabilities {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaCapabilities {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "MediaCapabilities"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MediaCapabilities {
    /// `MediaCapabilities.decodingInfo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "decodingInfo", throws, promise))]
    pub fn decoding_info(
        &self,
        configuration: &MediaDecodingConfiguration,
    ) -> Promised<Result<MediaCapabilitiesDecodingInfo, JsError>> {
        let _ = configuration;
        match self.absent {}
    }

    /// `MediaCapabilities.encodingInfo`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "encodingInfo", throws, promise))]
    pub fn encoding_info(
        &self,
        configuration: &MediaEncodingConfiguration,
    ) -> Promised<Result<MediaCapabilitiesEncodingInfo, JsError>> {
        let _ = configuration;
        match self.absent {}
    }
}

impl Navigator {
    /// `Navigator.mediaCapabilities`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "mediaCapabilities"))]
    pub fn media_capabilities(&self) -> MediaCapabilities {
        match self.absent {}
    }
}

impl WorkerNavigator {
    /// `WorkerNavigator.mediaCapabilities`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "mediaCapabilities"))]
    pub fn media_capabilities(&self) -> MediaCapabilities {
        match self.absent {}
    }
}

/// The dictionary `MediaCapabilitiesDecodingInfo`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct MediaCapabilitiesDecodingInfo {
    #[cfg_attr(rydshift, rydshift::host(member = "supported"))]
    pub supported: bool,
    #[cfg_attr(rydshift, rydshift::host(member = "smooth"))]
    pub smooth: bool,
    #[cfg_attr(rydshift, rydshift::host(member = "powerEfficient"))]
    pub power_efficient: bool,
    #[cfg_attr(rydshift, rydshift::host(member = "keySystemAccess"))]
    pub key_system_access: Option<MediaKeySystemAccess>,
    #[cfg_attr(rydshift, rydshift::host(member = "configuration"))]
    pub configuration: Option<MediaDecodingConfiguration>,
}

/// The dictionary `MediaCapabilitiesInfo`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct MediaCapabilitiesInfo {
    #[cfg_attr(rydshift, rydshift::host(member = "supported"))]
    pub supported: bool,
    #[cfg_attr(rydshift, rydshift::host(member = "smooth"))]
    pub smooth: bool,
    #[cfg_attr(rydshift, rydshift::host(member = "powerEfficient"))]
    pub power_efficient: bool,
}

/// The dictionary `MediaDecodingConfiguration`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct MediaDecodingConfiguration {
    #[cfg_attr(rydshift, rydshift::host(member = "video"))]
    pub video: Option<VideoConfiguration>,
    #[cfg_attr(rydshift, rydshift::host(member = "audio"))]
    pub audio: Option<AudioConfiguration>,
    #[cfg_attr(rydshift, rydshift::host(member = "type"))]
    pub type_: MediaDecodingType,
    #[cfg_attr(rydshift, rydshift::host(member = "keySystemConfiguration"))]
    pub key_system_configuration: Option<
        crate::Detected<
            crate::features::MediaDecodingConfigurationKeySystemConfiguration,
            MediaCapabilitiesKeySystemConfiguration,
        >,
    >,
}

/// The dictionary `MediaCapabilitiesEncodingInfo`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct MediaCapabilitiesEncodingInfo {
    #[cfg_attr(rydshift, rydshift::host(member = "supported"))]
    pub supported: bool,
    #[cfg_attr(rydshift, rydshift::host(member = "smooth"))]
    pub smooth: bool,
    #[cfg_attr(rydshift, rydshift::host(member = "powerEfficient"))]
    pub power_efficient: bool,
    #[cfg_attr(rydshift, rydshift::host(member = "configuration"))]
    pub configuration: Option<MediaEncodingConfiguration>,
}

/// The dictionary `MediaEncodingConfiguration`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct MediaEncodingConfiguration {
    #[cfg_attr(rydshift, rydshift::host(member = "video"))]
    pub video: Option<VideoConfiguration>,
    #[cfg_attr(rydshift, rydshift::host(member = "audio"))]
    pub audio: Option<AudioConfiguration>,
    #[cfg_attr(rydshift, rydshift::host(member = "type"))]
    pub type_: MediaEncodingType,
}

/// The dictionary `MediaConfiguration`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct MediaConfiguration {
    #[cfg_attr(rydshift, rydshift::host(member = "video"))]
    pub video: Option<VideoConfiguration>,
    #[cfg_attr(rydshift, rydshift::host(member = "audio"))]
    pub audio: Option<AudioConfiguration>,
}

/// The dictionary `VideoConfiguration`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct VideoConfiguration {
    #[cfg_attr(rydshift, rydshift::host(member = "contentType"))]
    pub content_type: String,
    #[cfg_attr(rydshift, rydshift::host(member = "width"))]
    pub width: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "height"))]
    pub height: u32,
    #[cfg_attr(rydshift, rydshift::host(member = "bitrate"))]
    pub bitrate: u64,
    #[cfg_attr(rydshift, rydshift::host(member = "framerate"))]
    pub framerate: f64,
    #[cfg_attr(rydshift, rydshift::host(member = "hasAlphaChannel"))]
    pub has_alpha_channel: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "hdrMetadataType"))]
    pub hdr_metadata_type: Option<HdrMetadataType>,
    #[cfg_attr(rydshift, rydshift::host(member = "colorGamut"))]
    pub color_gamut: Option<ColorGamut>,
    #[cfg_attr(rydshift, rydshift::host(member = "transferFunction"))]
    pub transfer_function: Option<TransferFunction>,
    #[cfg_attr(rydshift, rydshift::host(member = "scalabilityMode"))]
    pub scalability_mode: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "spatialScalability"))]
    pub spatial_scalability: Option<bool>,
}

/// The dictionary `AudioConfiguration`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct AudioConfiguration {
    #[cfg_attr(rydshift, rydshift::host(member = "contentType"))]
    pub content_type: String,
    #[cfg_attr(rydshift, rydshift::host(member = "channels"))]
    pub channels: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "bitrate"))]
    pub bitrate: Option<u64>,
    #[cfg_attr(rydshift, rydshift::host(member = "samplerate"))]
    pub samplerate: Option<u32>,
    #[cfg_attr(rydshift, rydshift::host(member = "spatialRendering"))]
    pub spatial_rendering: Option<bool>,
}
