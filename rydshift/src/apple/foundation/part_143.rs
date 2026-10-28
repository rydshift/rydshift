// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsKeyValueSharedObservers {
    /// `Foundation.NSKeyValueSharedObservers.snapshot()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "snapshot()"))]
    pub fn snapshot(&self) -> NsKeyValueSharedObserversSnapshot {
        match self.absent {}
    }
}

/// `Foundation.NSKeyValueSharedObserversSnapshot`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSKeyValueSharedObserversSnapshot")
)]
pub struct NsKeyValueSharedObserversSnapshot {
    absent: Absent,
}

impl Clone for NsKeyValueSharedObserversSnapshot {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsKeyValueSharedObserversSnapshot {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSKeyValueSharedObserversSnapshot`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsKeyValueSharedObserversSnapshot> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsKeyValueSharedObserversSnapshot) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `Foundation.NSKeyedArchiver`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSKeyedArchiver"))]
pub struct NsKeyedArchiver {
    absent: Absent,
}

impl Clone for NsKeyedArchiver {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsKeyedArchiver {
    /// The value as a `Foundation.NSCoder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_coder(&self) -> NsCoder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSKeyedArchiver`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsKeyedArchiver> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsKeyedArchiver) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsKeyedArchiver {
    /// `Foundation.NSKeyedArchiver.init(requiringSecureCoding:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(requiringSecureCoding:)"))]
    pub fn with_requiring_secure_coding(
        platform: Platform,
        requires_secure_coding: bool,
    ) -> NsKeyedArchiver {
        let _ = requires_secure_coding;
        platform.never()
    }

    /// `Foundation.NSKeyedArchiver.outputFormat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "outputFormat"))]
    pub fn output_format(&self) -> PropertyListSerializationPropertyListFormat {
        match self.absent {}
    }

    /// Sets `Foundation.NSKeyedArchiver.outputFormat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "outputFormat", set))]
    pub fn set_output_format(&self, value: PropertyListSerializationPropertyListFormat) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSKeyedArchiver.encodedData`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "encodedData"))]
    pub fn encoded_data(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `Foundation.NSKeyedArchiver.finishEncoding()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "finishEncoding()"))]
    pub fn finish_encoding(&self) {
        match self.absent {}
    }

    /// `Foundation.NSKeyedArchiver.encode(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(_:forKey:)"))]
    pub fn encode_for_key_bool(&self, value: bool, key: &str) {
        let _ = (value, key);
        match self.absent {}
    }

    /// `Foundation.NSKeyedArchiver.encode(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(_:forKey:)"))]
    pub fn encode_for_key_i32(&self, value: i32, key: &str) {
        let _ = (value, key);
        match self.absent {}
    }

    /// `Foundation.NSKeyedArchiver.encode(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(_:forKey:)"))]
    pub fn encode_for_key_i64(&self, value: i64, key: &str) {
        let _ = (value, key);
        match self.absent {}
    }

    /// `Foundation.NSKeyedArchiver.encode(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(_:forKey:)"))]
    pub fn encode_for_key_f32(&self, value: f32, key: &str) {
        let _ = (value, key);
        match self.absent {}
    }

    /// `Foundation.NSKeyedArchiver.encode(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(_:forKey:)"))]
    pub fn encode_for_key_f64(&self, value: f64, key: &str) {
        let _ = (value, key);
        match self.absent {}
    }
}

impl NsKeyedArchiver {
    /// `Foundation.NSKeyedArchiver.requiresSecureCoding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "requiresSecureCoding"))]
    pub fn requires_secure_coding(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NSKeyedArchiver.requiresSecureCoding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "requiresSecureCoding", set))]
    pub fn set_requires_secure_coding(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `Foundation.NSKeyedUnarchiver`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSKeyedUnarchiver"))]
pub struct NsKeyedUnarchiver {
    absent: Absent,
}

impl Clone for NsKeyedUnarchiver {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsKeyedUnarchiver {
    /// The value as a `Foundation.NSCoder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_coder(&self) -> NsCoder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSKeyedUnarchiver`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsKeyedUnarchiver> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsKeyedUnarchiver) -> bool {
        let _ = other;
        match self.absent {}
    }
}
