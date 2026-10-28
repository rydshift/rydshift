// What `media-capabilities` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `MediaDecodingType`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MediaDecodingType {
    #[cfg_attr(rydshift, rydshift::web(value = "file"))]
    File,
    #[cfg_attr(rydshift, rydshift::web(value = "media-source"))]
    MediaSource,
    #[cfg_attr(rydshift, rydshift::web(value = "webrtc"))]
    Webrtc(crate::features::MediaDecodingTypeWebrtc),
}

/// The dictionary `MediaCapabilitiesKeySystemConfiguration`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone)]
pub struct MediaCapabilitiesKeySystemConfiguration {
    #[cfg_attr(rydshift, rydshift::web(member = "keySystem"))]
    pub key_system: String,
    #[cfg_attr(rydshift, rydshift::web(member = "initDataType"))]
    pub init_data_type: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "distinctiveIdentifier"))]
    pub distinctive_identifier: Option<MediaKeysRequirement>,
    #[cfg_attr(rydshift, rydshift::web(member = "persistentState"))]
    pub persistent_state: Option<MediaKeysRequirement>,
    #[cfg_attr(rydshift, rydshift::web(member = "sessionTypes"))]
    pub session_types: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift::web(member = "audio"))]
    pub audio: Option<KeySystemTrackConfiguration>,
    #[cfg_attr(rydshift, rydshift::web(member = "video"))]
    pub video: Option<KeySystemTrackConfiguration>,
}

/// The enumeration `MediaEncodingType`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum MediaEncodingType {
    #[cfg_attr(rydshift, rydshift::web(value = "record"))]
    Record,
    #[cfg_attr(rydshift, rydshift::web(value = "webrtc"))]
    Webrtc(crate::features::MediaEncodingTypeWebrtc),
}

/// The enumeration `HdrMetadataType`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HdrMetadataType {
    #[cfg_attr(rydshift, rydshift::web(value = "smpteSt2086"))]
    SmpteSt2086,
    #[cfg_attr(rydshift, rydshift::web(value = "smpteSt2094-10"))]
    SmpteSt209410,
    #[cfg_attr(rydshift, rydshift::web(value = "smpteSt2094-40"))]
    SmpteSt209440,
}

/// The enumeration `ColorGamut`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ColorGamut {
    #[cfg_attr(rydshift, rydshift::web(value = "srgb"))]
    Srgb,
    #[cfg_attr(rydshift, rydshift::web(value = "p3"))]
    P3,
    #[cfg_attr(rydshift, rydshift::web(value = "rec2020"))]
    Rec2020,
}

/// The enumeration `TransferFunction`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum TransferFunction {
    #[cfg_attr(rydshift, rydshift::web(value = "srgb"))]
    Srgb,
    #[cfg_attr(rydshift, rydshift::web(value = "pq"))]
    Pq,
    #[cfg_attr(rydshift, rydshift::web(value = "hlg"))]
    Hlg,
}

/// The dictionary `KeySystemTrackConfiguration`.
#[cfg_attr(rydshift, rydshift::web(dictionary))]
#[derive(Clone, Default)]
pub struct KeySystemTrackConfiguration {
    #[cfg_attr(rydshift, rydshift::web(member = "robustness"))]
    pub robustness: Option<String>,
    #[cfg_attr(rydshift, rydshift::web(member = "encryptionScheme"))]
    pub encryption_scheme: Option<Option<String>>,
}
