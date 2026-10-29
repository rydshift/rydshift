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

    /// `Foundation.NSKeyedUnarchiver.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsKeyedUnarchiverDelegate> {
        match self.absent {}
    }

    /// Sets `Foundation.NSKeyedUnarchiver.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsKeyedUnarchiverDelegate>) {
        let _ = value;
        match self.absent {}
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
}

impl NsKeyedUnarchiver {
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

/// `any Foundation.NSKeyedUnarchiverDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.NSKeyedUnarchiverDelegate")
)]
pub struct AnyNsKeyedUnarchiverDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsKeyedUnarchiverDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsKeyedUnarchiverDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsKeyedUnarchiverDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsKeyedUnarchiverDelegate {
    /// An object that conforms to `Foundation.NSKeyedUnarchiverDelegate` by `value`'s impl of `NsKeyedUnarchiverDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsKeyedUnarchiverDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyNsKeyedUnarchiverDelegate {
        let _ = value;
        main.never()
    }
}

/// `Foundation.NSKeyedUnarchiverDelegate`, which a type conforms to through an adapter: `AnyNsKeyedUnarchiverDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "Foundation.NSKeyedUnarchiverDelegate")
)]
pub trait NsKeyedUnarchiverDelegate: Sized + 'static {}

/// `Foundation.NSLinguisticTag`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSLinguisticTag")
)]
pub struct NsLinguisticTag {
    pub(crate) absent: Absent,
}

impl Clone for NsLinguisticTag {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsLinguisticTag {
    /// `Foundation.NSLinguisticTag.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsLinguisticTag {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSLinguisticTag.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsLinguisticTag {
        let _ = raw_value;
        platform.never()
    }
}

/// `Foundation.NSLinguisticTagScheme`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSLinguisticTagScheme")
)]
pub struct NsLinguisticTagScheme {
    pub(crate) absent: Absent,
}

impl Clone for NsLinguisticTagScheme {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsLinguisticTagScheme {
    /// `Foundation.NSLinguisticTagScheme.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsLinguisticTagScheme {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSLinguisticTagScheme.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsLinguisticTagScheme {
        let _ = raw_value;
        platform.never()
    }
}
