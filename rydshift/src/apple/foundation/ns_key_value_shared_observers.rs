// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSKeyValueSharedObservers`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSKeyValueSharedObservers")
)]
pub struct NsKeyValueSharedObservers {
    pub(crate) absent: Absent,
}

impl Clone for NsKeyValueSharedObservers {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsKeyValueSharedObservers {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSKeyValueSharedObservers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsKeyValueSharedObservers> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsKeyValueSharedObservers) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
    pub(crate) absent: Absent,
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
    pub(crate) absent: Absent,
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

    /// `Foundation.NSKeyedArchiver.archivedData(withRootObject:requiringSecureCoding:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "archivedData(withRootObject:requiringSecureCoding:)",
            throws
        )
    )]
    pub fn archived_data(
        platform: Platform,
        object: &NsObject,
        requires_secure_coding: bool,
    ) -> Result<Vec<u8>, Error> {
        let _ = (object, requires_secure_coding);
        platform.never()
    }

    /// `Foundation.NSKeyedArchiver.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsKeyedArchiverDelegate> {
        match self.absent {}
    }

    /// Sets `Foundation.NSKeyedArchiver.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsKeyedArchiverDelegate>) {
        let _ = value;
        match self.absent {}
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
    pub fn encode_for_key_option_ns_object(&self, object: Option<&NsObject>, key: &str) {
        let _ = (object, key);
        match self.absent {}
    }

    /// `Foundation.NSKeyedArchiver.encodeConditionalObject(_:forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encodeConditionalObject(_:forKey:)")
    )]
    pub fn encode_conditional_object(&self, object: Option<&NsObject>, key: &str) {
        let _ = (object, key);
        match self.absent {}
    }
}
