// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextCheckingResult {
    /// `Foundation.NSTextCheckingResult.dashCheckingResult(range:replacementString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "dashCheckingResult(range:replacementString:)")
    )]
    pub fn dash_checking_result(
        platform: Platform,
        range: NsRange,
        replacement_string: &str,
    ) -> NsTextCheckingResult {
        let _ = (range, replacement_string);
        platform.never()
    }

    /// `Foundation.NSTextCheckingResult.replacementCheckingResult(range:replacementString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "replacementCheckingResult(range:replacementString:)"
        )
    )]
    pub fn replacement_checking_result(
        platform: Platform,
        range: NsRange,
        replacement_string: &str,
    ) -> NsTextCheckingResult {
        let _ = (range, replacement_string);
        platform.never()
    }

    /// `Foundation.NSTextCheckingResult.correctionCheckingResult(range:replacementString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "correctionCheckingResult(range:replacementString:)")
    )]
    pub fn correction_checking_result_range_replacement_string(
        platform: Platform,
        range: NsRange,
        replacement_string: &str,
    ) -> NsTextCheckingResult {
        let _ = (range, replacement_string);
        platform.never()
    }

    /// `Foundation.NSTextCheckingResult.correctionCheckingResult(range:replacementString:alternativeStrings:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "correctionCheckingResult(range:replacementString:alternativeStrings:)"
        )
    )]
    pub fn correction_checking_result_range_replacement_string_alternative_strings(
        platform: Platform,
        range: NsRange,
        replacement_string: &str,
        alternative_strings: &[&str],
    ) -> NsTextCheckingResult {
        let _ = (range, replacement_string, alternative_strings);
        platform.never()
    }

    /// `Foundation.NSTextCheckingResult.phoneNumberCheckingResult(range:phoneNumber:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "phoneNumberCheckingResult(range:phoneNumber:)")
    )]
    pub fn phone_number_checking_result(
        platform: Platform,
        range: NsRange,
        phone_number: &str,
    ) -> NsTextCheckingResult {
        let _ = (range, phone_number);
        platform.never()
    }

    /// `Foundation.NSTextCheckingResult.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextCheckingResult {
        platform.never()
    }

    /// `Foundation.NSTextCheckingResult.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSTextCheckingResult.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSUbiquitousKeyValueStore`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSUbiquitousKeyValueStore")
)]
pub struct NsUbiquitousKeyValueStore {
    pub(crate) absent: Absent,
}

impl Clone for NsUbiquitousKeyValueStore {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsUbiquitousKeyValueStore {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSUbiquitousKeyValueStore`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsUbiquitousKeyValueStore> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsUbiquitousKeyValueStore) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsUbiquitousKeyValueStore {
    /// `Foundation.NSUbiquitousKeyValueStore.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> NsUbiquitousKeyValueStore {
        platform.never()
    }

    /// `Foundation.NSUbiquitousKeyValueStore.removeObject(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeObject(forKey:)"))]
    pub fn remove_object(&self, a_key: &str) {
        let _ = a_key;
        match self.absent {}
    }

    /// `Foundation.NSUbiquitousKeyValueStore.string(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(forKey:)"))]
    pub fn string(&self, a_key: &str) -> Option<String> {
        let _ = a_key;
        match self.absent {}
    }

    /// `Foundation.NSUbiquitousKeyValueStore.data(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "data(forKey:)"))]
    pub fn data(&self, a_key: &str) -> Option<Vec<u8>> {
        let _ = a_key;
        match self.absent {}
    }

    /// `Foundation.NSUbiquitousKeyValueStore.longLong(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "longLong(forKey:)"))]
    pub fn long_long(&self, a_key: &str) -> i64 {
        let _ = a_key;
        match self.absent {}
    }

    /// `Foundation.NSUbiquitousKeyValueStore.double(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "double(forKey:)"))]
    pub fn double(&self, a_key: &str) -> f64 {
        let _ = a_key;
        match self.absent {}
    }

    /// `Foundation.NSUbiquitousKeyValueStore.bool(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "bool(forKey:)"))]
    pub fn bool(&self, a_key: &str) -> bool {
        let _ = a_key;
        match self.absent {}
    }

    /// `Foundation.NSUbiquitousKeyValueStore.set(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set(_:forKey:)"))]
    pub fn set_for_key_option_str(&self, a_string: Option<&str>, a_key: &str) {
        let _ = (a_string, a_key);
        match self.absent {}
    }

    /// `Foundation.NSUbiquitousKeyValueStore.set(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set(_:forKey:)"))]
    pub fn set_for_key_option_u8(&self, a_data: Option<&[u8]>, a_key: &str) {
        let _ = (a_data, a_key);
        match self.absent {}
    }

    /// `Foundation.NSUbiquitousKeyValueStore.set(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set(_:forKey:)"))]
    pub fn set_for_key_i64(&self, value: i64, a_key: &str) {
        let _ = (value, a_key);
        match self.absent {}
    }
}
