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

    /// `Foundation.NSCoder.encode(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(_:)"))]
    pub fn encode_option_ns_object(&self, object: Option<&NsObject>) {
        let _ = object;
        match self.absent {}
    }

    /// `Foundation.NSCoder.encodeRootObject(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encodeRootObject(_:)"))]
    pub fn encode_root_object(&self, root_object: &NsObject) {
        let _ = root_object;
        match self.absent {}
    }

    /// `Foundation.NSCoder.encodeBycopyObject(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encodeBycopyObject(_:)"))]
    pub fn encode_bycopy_object(&self, an_object: Option<&NsObject>) {
        let _ = an_object;
        match self.absent {}
    }

    /// `Foundation.NSCoder.encodeByrefObject(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encodeByrefObject(_:)"))]
    pub fn encode_byref_object(&self, an_object: Option<&NsObject>) {
        let _ = an_object;
        match self.absent {}
    }

    /// `Foundation.NSCoder.encodeConditionalObject(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encodeConditionalObject(_:)"))]
    pub fn encode_conditional_object(&self, object: Option<&NsObject>) {
        let _ = object;
        match self.absent {}
    }
}

impl NsCoder {
    /// `Foundation.NSCoder.encodePropertyList(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encodePropertyList(_:)", available = "macOS 15.0")
    )]
    pub fn encode_property_list(&self, a_property_list: &NsObject) {
        let _ = a_property_list;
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
    pub fn encode_for_key_option_ns_object(&self, object: Option<&NsObject>, key: &str) {
        let _ = (object, key);
        match self.absent {}
    }

    /// `Foundation.NSCoder.encodeConditionalObject(_:forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "encodeConditionalObject(_:forKey:)")
    )]
    pub fn encode_conditional_object_for_key(&self, object: Option<&NsObject>, key: &str) {
        let _ = (object, key);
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
}
