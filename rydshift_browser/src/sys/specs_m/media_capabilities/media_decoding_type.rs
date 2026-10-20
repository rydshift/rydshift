// What `media-capabilities` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `MediaDecodingType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MediaDecodingType {
    #[cfg_attr(rydshift, rydshift::host(value = "file"))]
    File,
    #[cfg_attr(rydshift, rydshift::host(value = "media-source"))]
    MediaSource,
    #[cfg_attr(rydshift, rydshift::host(value = "webrtc"))]
    Webrtc(crate::features::MediaDecodingTypeWebrtc),
}

/// The dictionary `MediaCapabilitiesKeySystemConfiguration`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone)]
pub struct MediaCapabilitiesKeySystemConfiguration {
    #[cfg_attr(rydshift, rydshift::host(member = "keySystem"))]
    pub key_system: String,
    #[cfg_attr(rydshift, rydshift::host(member = "initDataType"))]
    pub init_data_type: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "distinctiveIdentifier"))]
    pub distinctive_identifier: Option<MediaKeysRequirement>,
    #[cfg_attr(rydshift, rydshift::host(member = "persistentState"))]
    pub persistent_state: Option<MediaKeysRequirement>,
    #[cfg_attr(rydshift, rydshift::host(member = "sessionTypes"))]
    pub session_types: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift::host(member = "audio"))]
    pub audio: Option<KeySystemTrackConfiguration>,
    #[cfg_attr(rydshift, rydshift::host(member = "video"))]
    pub video: Option<KeySystemTrackConfiguration>,
}

/// The enumeration `MediaEncodingType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MediaEncodingType {
    #[cfg_attr(rydshift, rydshift::host(value = "record"))]
    Record,
    #[cfg_attr(rydshift, rydshift::host(value = "webrtc"))]
    Webrtc(crate::features::MediaEncodingTypeWebrtc),
}

/// The enumeration `HdrMetadataType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HdrMetadataType {
    #[cfg_attr(rydshift, rydshift::host(value = "smpteSt2086"))]
    SmpteSt2086,
    #[cfg_attr(rydshift, rydshift::host(value = "smpteSt2094-10"))]
    SmpteSt209410,
    #[cfg_attr(rydshift, rydshift::host(value = "smpteSt2094-40"))]
    SmpteSt209440,
}

/// The enumeration `ColorGamut`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ColorGamut {
    #[cfg_attr(rydshift, rydshift::host(value = "srgb"))]
    Srgb,
    #[cfg_attr(rydshift, rydshift::host(value = "p3"))]
    P3,
    #[cfg_attr(rydshift, rydshift::host(value = "rec2020"))]
    Rec2020,
}

/// The enumeration `TransferFunction`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TransferFunction {
    #[cfg_attr(rydshift, rydshift::host(value = "srgb"))]
    Srgb,
    #[cfg_attr(rydshift, rydshift::host(value = "pq"))]
    Pq,
    #[cfg_attr(rydshift, rydshift::host(value = "hlg"))]
    Hlg,
}

/// The dictionary `KeySystemTrackConfiguration`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct KeySystemTrackConfiguration {
    #[cfg_attr(rydshift, rydshift::host(member = "robustness"))]
    pub robustness: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "encryptionScheme"))]
    pub encryption_scheme: Option<Option<String>>,
}
