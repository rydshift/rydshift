// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsKeyedArchiver {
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

/// `any Foundation.NSKeyedArchiverDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.NSKeyedArchiverDelegate")
)]
pub struct AnyNsKeyedArchiverDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsKeyedArchiverDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsKeyedArchiverDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsKeyedArchiverDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsKeyedArchiverDelegate {
    /// An object that conforms to `Foundation.NSKeyedArchiverDelegate` by `value`'s impl of `NsKeyedArchiverDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsKeyedArchiverDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyNsKeyedArchiverDelegate {
        let _ = value;
        main.never()
    }
}

/// `Foundation.NSKeyedArchiverDelegate`, which a type conforms to through an adapter: `AnyNsKeyedArchiverDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "Foundation.NSKeyedArchiverDelegate")
)]
pub trait NsKeyedArchiverDelegate: Sized + 'static {}

/// `Foundation.NSKeyedUnarchiver`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSKeyedUnarchiver"))]
pub struct NsKeyedUnarchiver {
    pub(crate) absent: Absent,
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
