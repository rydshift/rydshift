// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCoder {
    /// `Foundation.NSCoder.encode(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(_:forKey:)"))]
    pub fn encode_for_key_f64(&self, value: f64, key: &str) {
        let _ = (value, key);
        match self.absent {}
    }

    /// `Foundation.NSCoder.containsValue(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "containsValue(forKey:)"))]
    pub fn contains_value(&self, key: &str) -> bool {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSCoder.decodeBool(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "decodeBool(forKey:)"))]
    pub fn decode_bool(&self, key: &str) -> bool {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSCoder.decodeCInt(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "decodeCInt(forKey:)"))]
    pub fn decode_c_int(&self, key: &str) -> i32 {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSCoder.decodeInt32(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "decodeInt32(forKey:)"))]
    pub fn decode_int32(&self, key: &str) -> i32 {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSCoder.decodeInt64(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "decodeInt64(forKey:)"))]
    pub fn decode_int64(&self, key: &str) -> i64 {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSCoder.decodeFloat(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "decodeFloat(forKey:)"))]
    pub fn decode_float(&self, key: &str) -> f32 {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSCoder.decodeDouble(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "decodeDouble(forKey:)"))]
    pub fn decode_double(&self, key: &str) -> f64 {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSCoder.encode(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(_:forKey:)"))]
    pub fn encode_for_key_isize(&self, value: isize, key: &str) {
        let _ = (value, key);
        match self.absent {}
    }

    /// `Foundation.NSCoder.decodeInteger(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "decodeInteger(forKey:)"))]
    pub fn decode_integer(&self, key: &str) -> isize {
        let _ = key;
        match self.absent {}
    }
}

impl NsCoder {
    /// `Foundation.NSCoder.requiresSecureCoding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "requiresSecureCoding"))]
    pub fn requires_secure_coding(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSCoder.decodingFailurePolicy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "decodingFailurePolicy"))]
    pub fn decoding_failure_policy(&self) -> NsCoderDecodingFailurePolicy {
        match self.absent {}
    }

    /// `Foundation.NSCoder.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsCoder {
        platform.never()
    }
}

/// `Foundation.NSCoder.DecodingFailurePolicy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSCoder.DecodingFailurePolicy")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsCoderDecodingFailurePolicy(pub isize);

impl NsCoderDecodingFailurePolicy {
    /// `Foundation.NSCoder.DecodingFailurePolicy.raiseException`.
    pub const RAISE_EXCEPTION: NsCoderDecodingFailurePolicy = NsCoderDecodingFailurePolicy(0);

    /// `Foundation.NSCoder.DecodingFailurePolicy.setErrorAndReturn`.
    pub const SET_ERROR_AND_RETURN: NsCoderDecodingFailurePolicy = NsCoderDecodingFailurePolicy(1);
}

/// `any Foundation.NSCoding`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "Foundation.NSCoding"))]
pub struct AnyNsCoding {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsCoding {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsCoding {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsCoding) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `Foundation.NSCollectionChangeType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSCollectionChangeType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsCollectionChangeType(pub isize);

impl NsCollectionChangeType {
    /// `Foundation.NSCollectionChangeType.insert`.
    pub const INSERT: NsCollectionChangeType = NsCollectionChangeType(0);

    /// `Foundation.NSCollectionChangeType.remove`.
    pub const REMOVE: NsCollectionChangeType = NsCollectionChangeType(1);
}

/// `Foundation.NSComparisonPredicate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSComparisonPredicate")
)]
pub struct NsComparisonPredicate {
    pub(crate) absent: Absent,
}

impl Clone for NsComparisonPredicate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsComparisonPredicate {
    /// The value as a `Foundation.NSPredicate`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_predicate(&self) -> NsPredicate {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSComparisonPredicate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsComparisonPredicate> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsComparisonPredicate) -> bool {
        let _ = other;
        match self.absent {}
    }
}
