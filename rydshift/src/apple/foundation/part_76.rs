// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl JsonDecoder {
    /// `Foundation.JSONDecoder.allowsJSON5`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsJSON5"))]
    pub fn allows_json5(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.JSONDecoder.allowsJSON5`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsJSON5", set))]
    pub fn set_allows_json5(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.JSONDecoder.assumesTopLevelDictionary`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "assumesTopLevelDictionary"))]
    pub fn assumes_top_level_dictionary(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.JSONDecoder.assumesTopLevelDictionary`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "assumesTopLevelDictionary", set)
    )]
    pub fn set_assumes_top_level_dictionary(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.JSONDecoder.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> JsonDecoder {
        platform.never()
    }
}

/// `Foundation.JSONEncoder`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.JSONEncoder"))]
pub struct JsonEncoder {
    pub(crate) absent: Absent,
}

impl Clone for JsonEncoder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl JsonEncoder {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &JsonEncoder) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl JsonEncoder {
    /// `Foundation.JSONEncoder.outputFormatting`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "outputFormatting"))]
    pub fn output_formatting(&self) -> JsonEncoderOutputFormatting {
        match self.absent {}
    }

    /// Sets `Foundation.JSONEncoder.outputFormatting`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "outputFormatting", set))]
    pub fn set_output_formatting(&self, value: &JsonEncoderOutputFormatting) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.JSONEncoder.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> JsonEncoder {
        platform.never()
    }
}

/// `Foundation.JSONEncoder.OutputFormatting`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.JSONEncoder.OutputFormatting")
)]
pub struct JsonEncoderOutputFormatting {
    pub(crate) absent: Absent,
}

impl Clone for JsonEncoderOutputFormatting {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl JsonEncoderOutputFormatting {
    /// `Foundation.JSONEncoder.OutputFormatting.prettyPrinted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "prettyPrinted"))]
    pub fn pretty_printed(platform: Platform) -> JsonEncoderOutputFormatting {
        platform.never()
    }

    /// `Foundation.JSONEncoder.OutputFormatting.sortedKeys`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sortedKeys"))]
    pub fn sorted_keys(platform: Platform) -> JsonEncoderOutputFormatting {
        platform.never()
    }

    /// `Foundation.JSONEncoder.OutputFormatting.withoutEscapingSlashes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "withoutEscapingSlashes")
    )]
    pub fn without_escaping_slashes(platform: Platform) -> JsonEncoderOutputFormatting {
        platform.never()
    }
}

/// `Foundation.JSONSerialization`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.JSONSerialization"))]
pub struct JsonSerialization {
    pub(crate) absent: Absent,
}

impl Clone for JsonSerialization {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl JsonSerialization {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.JSONSerialization`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<JsonSerialization> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &JsonSerialization) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl JsonSerialization {
    /// `Foundation.JSONSerialization.isValidJSONObject(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "isValidJSONObject(_:)")
    )]
    pub fn is_valid_json_object(platform: Platform, obj: &NsObject) -> bool {
        let _ = obj;
        platform.never()
    }

    /// `Foundation.JSONSerialization.data(withJSONObject:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "data(withJSONObject:options:)", throws)
    )]
    pub fn data(
        platform: Platform,
        obj: &NsObject,
        opt: JsonSerializationWritingOptions,
    ) -> Result<Vec<u8>, Error> {
        let _ = (obj, opt);
        platform.never()
    }

    /// `Foundation.JSONSerialization.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> JsonSerialization {
        platform.never()
    }
}
