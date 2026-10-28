// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsKeyedUnarchiver {
    /// `Foundation.NSKeyedUnarchiver.init(forReadingFrom:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forReadingFrom:)", throws))]
    pub fn with_for_reading_from(
        platform: Platform,
        data: &[u8],
    ) -> Result<NsKeyedUnarchiver, Error> {
        let _ = data;
        platform.never()
    }

    /// `Foundation.NSKeyedUnarchiver.finishDecoding()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "finishDecoding()"))]
    pub fn finish_decoding(&self) {
        match self.absent {}
    }

    /// `Foundation.NSKeyedUnarchiver.containsValue(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "containsValue(forKey:)"))]
    pub fn contains_value(&self, key: &str) -> bool {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSKeyedUnarchiver.decodeBool(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "decodeBool(forKey:)"))]
    pub fn decode_bool(&self, key: &str) -> bool {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSKeyedUnarchiver.decodeInt32(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "decodeInt32(forKey:)"))]
    pub fn decode_int32(&self, key: &str) -> i32 {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSKeyedUnarchiver.decodeInt64(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "decodeInt64(forKey:)"))]
    pub fn decode_int64(&self, key: &str) -> i64 {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSKeyedUnarchiver.decodeFloat(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "decodeFloat(forKey:)"))]
    pub fn decode_float(&self, key: &str) -> f32 {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSKeyedUnarchiver.decodeDouble(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "decodeDouble(forKey:)"))]
    pub fn decode_double(&self, key: &str) -> f64 {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSKeyedUnarchiver.requiresSecureCoding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "requiresSecureCoding"))]
    pub fn requires_secure_coding(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NSKeyedUnarchiver.requiresSecureCoding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "requiresSecureCoding", set))]
    pub fn set_requires_secure_coding(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsKeyedUnarchiver {
    /// `Foundation.NSKeyedUnarchiver.decodingFailurePolicy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "decodingFailurePolicy"))]
    pub fn decoding_failure_policy(&self) -> NsCoderDecodingFailurePolicy {
        match self.absent {}
    }

    /// Sets `Foundation.NSKeyedUnarchiver.decodingFailurePolicy`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "decodingFailurePolicy", set)
    )]
    pub fn set_decoding_failure_policy(&self, value: NsCoderDecodingFailurePolicy) {
        let _ = value;
        match self.absent {}
    }
}

/// `Foundation.NSLinguisticTagger.Options`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSLinguisticTagger.Options", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsLinguisticTaggerOptions(pub usize);

impl NsLinguisticTaggerOptions {
    /// `Foundation.NSLinguisticTagger.Options.omitWords`.
    pub const OMIT_WORDS: NsLinguisticTaggerOptions = NsLinguisticTaggerOptions(1);

    /// `Foundation.NSLinguisticTagger.Options.omitPunctuation`.
    pub const OMIT_PUNCTUATION: NsLinguisticTaggerOptions = NsLinguisticTaggerOptions(2);

    /// `Foundation.NSLinguisticTagger.Options.omitWhitespace`.
    pub const OMIT_WHITESPACE: NsLinguisticTaggerOptions = NsLinguisticTaggerOptions(4);

    /// `Foundation.NSLinguisticTagger.Options.omitOther`.
    pub const OMIT_OTHER: NsLinguisticTaggerOptions = NsLinguisticTaggerOptions(8);

    /// `Foundation.NSLinguisticTagger.Options.joinNames`.
    pub const JOIN_NAMES: NsLinguisticTaggerOptions = NsLinguisticTaggerOptions(16);
}

impl std::ops::BitOr for NsLinguisticTaggerOptions {
    type Output = NsLinguisticTaggerOptions;

    fn bitor(self, other: NsLinguisticTaggerOptions) -> NsLinguisticTaggerOptions {
        NsLinguisticTaggerOptions(self.0 | other.0)
    }
}

/// `Foundation.NSLinguisticTaggerUnit`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSLinguisticTaggerUnit")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsLinguisticTaggerUnit(pub isize);

impl NsLinguisticTaggerUnit {
    /// `Foundation.NSLinguisticTaggerUnit.word`.
    pub const WORD: NsLinguisticTaggerUnit = NsLinguisticTaggerUnit(0);

    /// `Foundation.NSLinguisticTaggerUnit.sentence`.
    pub const SENTENCE: NsLinguisticTaggerUnit = NsLinguisticTaggerUnit(1);

    /// `Foundation.NSLinguisticTaggerUnit.paragraph`.
    pub const PARAGRAPH: NsLinguisticTaggerUnit = NsLinguisticTaggerUnit(2);

    /// `Foundation.NSLinguisticTaggerUnit.document`.
    pub const DOCUMENT: NsLinguisticTaggerUnit = NsLinguisticTaggerUnit(3);
}

/// `Foundation.NSLocale`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSLocale"))]
pub struct NsLocale {
    absent: Absent,
}

impl Clone for NsLocale {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsLocale {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSLocale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsLocale> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsLocale) -> bool {
        let _ = other;
        match self.absent {}
    }
}
