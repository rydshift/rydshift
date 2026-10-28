// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCoder {
    /// `Foundation.NSCoder.decodeSize(forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "decodeSize(forKey:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn decode_size_for_key(&self, key: &str) -> CgSize {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSCoder.decodeRect(forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "decodeRect(forKey:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn decode_rect_for_key(&self, key: &str) -> CgRect {
        let _ = key;
        match self.absent {}
    }

    /// `Foundation.NSCoder.encode(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(_:)"))]
    pub fn encode_u8(&self, data: &[u8]) {
        let _ = data;
        match self.absent {}
    }

    /// `Foundation.NSCoder.decodeData()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "decodeData()"))]
    pub fn decode_data(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// `Foundation.NSCoder.version(forClassName:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "version(forClassName:)"))]
    pub fn version(&self, class_name: &str) -> isize {
        let _ = class_name;
        match self.absent {}
    }

    /// `Foundation.NSCoder.systemVersion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "systemVersion"))]
    pub fn system_version(&self) -> u32 {
        match self.absent {}
    }

    /// `Foundation.NSCoder.allowsKeyedCoding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsKeyedCoding"))]
    pub fn allows_keyed_coding(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSCoder.encode(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(_:forKey:)"))]
    pub fn encode_for_key_bool(&self, value: bool, key: &str) {
        let _ = (value, key);
        match self.absent {}
    }

    /// `Foundation.NSCoder.encodeCInt(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encodeCInt(_:forKey:)"))]
    pub fn encode_c_int(&self, value: i32, key: &str) {
        let _ = (value, key);
        match self.absent {}
    }

    /// `Foundation.NSCoder.encode(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(_:forKey:)"))]
    pub fn encode_for_key_i32(&self, value: i32, key: &str) {
        let _ = (value, key);
        match self.absent {}
    }
}

impl NsCoder {
    /// `Foundation.NSCoder.encode(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(_:forKey:)"))]
    pub fn encode_for_key_i64(&self, value: i64, key: &str) {
        let _ = (value, key);
        match self.absent {}
    }

    /// `Foundation.NSCoder.encode(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(_:forKey:)"))]
    pub fn encode_for_key_f32(&self, value: f32, key: &str) {
        let _ = (value, key);
        match self.absent {}
    }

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
}

impl NsCoder {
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
