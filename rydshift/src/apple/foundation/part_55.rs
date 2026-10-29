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

    /// `Foundation.NSCoder.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsCoder {
        platform.never()
    }
}

/// `Foundation.NSComparisonPredicate.Modifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSComparisonPredicate.Modifier")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsComparisonPredicateModifier(pub usize);

impl NsComparisonPredicateModifier {
    /// `Foundation.NSComparisonPredicate.Modifier.direct`.
    pub const DIRECT: NsComparisonPredicateModifier = NsComparisonPredicateModifier(0);

    /// `Foundation.NSComparisonPredicate.Modifier.all`.
    pub const ALL: NsComparisonPredicateModifier = NsComparisonPredicateModifier(1);

    /// `Foundation.NSComparisonPredicate.Modifier.any`.
    pub const ANY: NsComparisonPredicateModifier = NsComparisonPredicateModifier(2);
}

/// `any Foundation.NSCopying`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "Foundation.NSCopying"))]
pub struct AnyNsCopying {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsCopying {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsCopying {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsCopying) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `Foundation.NSData`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSData"))]
pub struct NsData {
    pub(crate) absent: Absent,
}

impl Clone for NsData {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsData {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSData`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsData> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsData) -> bool {
        let _ = other;
        match self.absent {}
    }
}
