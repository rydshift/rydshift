// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `StringOrAudioSinkOptions` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum StringOrAudioSinkOptions {
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
    AudioSinkOptions(Box<AudioSinkOptions>),
}

impl From<String> for StringOrAudioSinkOptions {
    fn from(value: String) -> Self {
        StringOrAudioSinkOptions::String(value)
    }
}

impl From<&str> for StringOrAudioSinkOptions {
    fn from(value: &str) -> Self {
        StringOrAudioSinkOptions::String(value.to_string())
    }
}

impl From<AudioSinkOptions> for StringOrAudioSinkOptions {
    fn from(value: AudioSinkOptions) -> Self {
        StringOrAudioSinkOptions::AudioSinkOptions(Box::new(value))
    }
}

/// One of the platform's types the union `BufferSourceOrJsonWebKey` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum BufferSourceOrJsonWebKey {
    BufferSource(Vec<u8>),
    JsonWebKey(Box<JsonWebKey>),
}

impl From<Vec<u8>> for BufferSourceOrJsonWebKey {
    fn from(value: Vec<u8>) -> Self {
        BufferSourceOrJsonWebKey::BufferSource(value)
    }
}

impl From<JsonWebKey> for BufferSourceOrJsonWebKey {
    fn from(value: JsonWebKey) -> Self {
        BufferSourceOrJsonWebKey::JsonWebKey(Box::new(value))
    }
}

/// One of the platform's types the union `UnsignedLongOrUnsignedLongSequence` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum UnsignedLongOrUnsignedLongSequence {
    #[cfg_attr(rydshift, rydshift::host(type_of = "number"))]
    UnsignedLong(u32),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Array"))]
    UnsignedLongSequence(Vec<u32>),
}

impl From<u32> for UnsignedLongOrUnsignedLongSequence {
    fn from(value: u32) -> Self {
        UnsignedLongOrUnsignedLongSequence::UnsignedLong(value)
    }
}

impl From<Vec<u32>> for UnsignedLongOrUnsignedLongSequence {
    fn from(value: Vec<u32>) -> Self {
        UnsignedLongOrUnsignedLongSequence::UnsignedLongSequence(value)
    }
}

/// One of the platform's types the union `StringSequenceSequenceOrStringRecordOrString` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum StringSequenceSequenceOrStringRecordOrString {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Array"))]
    StringSequenceSequence(Vec<Vec<String>>),
    StringRecord(Vec<(String, String)>),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
}

impl From<Vec<Vec<String>>> for StringSequenceSequenceOrStringRecordOrString {
    fn from(value: Vec<Vec<String>>) -> Self {
        StringSequenceSequenceOrStringRecordOrString::StringSequenceSequence(value)
    }
}

impl From<Vec<(String, String)>> for StringSequenceSequenceOrStringRecordOrString {
    fn from(value: Vec<(String, String)>) -> Self {
        StringSequenceSequenceOrStringRecordOrString::StringRecord(value)
    }
}

impl From<String> for StringSequenceSequenceOrStringRecordOrString {
    fn from(value: String) -> Self {
        StringSequenceSequenceOrStringRecordOrString::String(value)
    }
}

impl From<&str> for StringSequenceSequenceOrStringRecordOrString {
    fn from(value: &str) -> Self {
        StringSequenceSequenceOrStringRecordOrString::String(value.to_string())
    }
}

/// One of the platform's types the union `MediaStreamTrackAudioStatsOrMediaStreamTrackVideoStats` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum MediaStreamTrackAudioStatsOrMediaStreamTrackVideoStats {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "MediaStreamTrackAudioStats"))]
    MediaStreamTrackAudioStats(MediaStreamTrackAudioStats),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "MediaStreamTrackVideoStats"))]
    MediaStreamTrackVideoStats(MediaStreamTrackVideoStats),
}

impl From<MediaStreamTrackAudioStats> for MediaStreamTrackAudioStatsOrMediaStreamTrackVideoStats {
    fn from(value: MediaStreamTrackAudioStats) -> Self {
        MediaStreamTrackAudioStatsOrMediaStreamTrackVideoStats::MediaStreamTrackAudioStats(value)
    }
}

impl From<MediaStreamTrackVideoStats> for MediaStreamTrackAudioStatsOrMediaStreamTrackVideoStats {
    fn from(value: MediaStreamTrackVideoStats) -> Self {
        MediaStreamTrackAudioStatsOrMediaStreamTrackVideoStats::MediaStreamTrackVideoStats(value)
    }
}

/// One of the platform's types the union `UnrestrictedDoubleOrCssNumericValueOrString` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum UnrestrictedDoubleOrCssNumericValueOrString {
    #[cfg_attr(rydshift, rydshift::host(type_of = "number"))]
    UnrestrictedDouble(f64),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CSSNumericValue"))]
    CssNumericValue(CssNumericValue),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
}

impl From<f64> for UnrestrictedDoubleOrCssNumericValueOrString {
    fn from(value: f64) -> Self {
        UnrestrictedDoubleOrCssNumericValueOrString::UnrestrictedDouble(value)
    }
}

impl From<CssNumericValue> for UnrestrictedDoubleOrCssNumericValueOrString {
    fn from(value: CssNumericValue) -> Self {
        UnrestrictedDoubleOrCssNumericValueOrString::CssNumericValue(value)
    }
}

impl From<String> for UnrestrictedDoubleOrCssNumericValueOrString {
    fn from(value: String) -> Self {
        UnrestrictedDoubleOrCssNumericValueOrString::String(value)
    }
}

impl From<&str> for UnrestrictedDoubleOrCssNumericValueOrString {
    fn from(value: &str) -> Self {
        UnrestrictedDoubleOrCssNumericValueOrString::String(value.to_string())
    }
}

/// One of the platform's types the union `BooleanOrString` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum BooleanOrString {
    #[cfg_attr(rydshift, rydshift::host(type_of = "boolean"))]
    Boolean(bool),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
}

impl From<bool> for BooleanOrString {
    fn from(value: bool) -> Self {
        BooleanOrString::Boolean(value)
    }
}

impl From<String> for BooleanOrString {
    fn from(value: String) -> Self {
        BooleanOrString::String(value)
    }
}

impl From<&str> for BooleanOrString {
    fn from(value: &str) -> Self {
        BooleanOrString::String(value.to_string())
    }
}
