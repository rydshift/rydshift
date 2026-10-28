// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `Foundation.JSONSerialization.ReadingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.JSONSerialization.ReadingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct JsonSerializationReadingOptions(pub usize);

impl std::ops::BitOr for JsonSerializationReadingOptions {
    type Output = JsonSerializationReadingOptions;

    fn bitor(self, other: JsonSerializationReadingOptions) -> JsonSerializationReadingOptions {
        JsonSerializationReadingOptions(self.0 | other.0)
    }
}

impl JsonSerializationReadingOptions {
    /// `Foundation.JSONSerialization.ReadingOptions.mutableContainers`.
    pub const MUTABLE_CONTAINERS: JsonSerializationReadingOptions =
        JsonSerializationReadingOptions(1);

    /// `Foundation.JSONSerialization.ReadingOptions.mutableLeaves`.
    pub const MUTABLE_LEAVES: JsonSerializationReadingOptions = JsonSerializationReadingOptions(2);

    /// `Foundation.JSONSerialization.ReadingOptions.fragmentsAllowed`.
    pub const FRAGMENTS_ALLOWED: JsonSerializationReadingOptions =
        JsonSerializationReadingOptions(4);

    /// `Foundation.JSONSerialization.ReadingOptions.json5Allowed`.
    pub const JSON_5_ALLOWED: JsonSerializationReadingOptions = JsonSerializationReadingOptions(8);

    /// `Foundation.JSONSerialization.ReadingOptions.topLevelDictionaryAssumed`.
    pub const TOP_LEVEL_DICTIONARY_ASSUMED: JsonSerializationReadingOptions =
        JsonSerializationReadingOptions(16);
}

/// `Foundation.JSONSerialization.WritingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.JSONSerialization.WritingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct JsonSerializationWritingOptions(pub usize);

impl std::ops::BitOr for JsonSerializationWritingOptions {
    type Output = JsonSerializationWritingOptions;

    fn bitor(self, other: JsonSerializationWritingOptions) -> JsonSerializationWritingOptions {
        JsonSerializationWritingOptions(self.0 | other.0)
    }
}

impl JsonSerializationWritingOptions {
    /// `Foundation.JSONSerialization.WritingOptions.prettyPrinted`.
    pub const PRETTY_PRINTED: JsonSerializationWritingOptions = JsonSerializationWritingOptions(1);

    /// `Foundation.JSONSerialization.WritingOptions.sortedKeys`.
    pub const SORTED_KEYS: JsonSerializationWritingOptions = JsonSerializationWritingOptions(2);

    /// `Foundation.JSONSerialization.WritingOptions.fragmentsAllowed`.
    pub const FRAGMENTS_ALLOWED: JsonSerializationWritingOptions =
        JsonSerializationWritingOptions(4);

    /// `Foundation.JSONSerialization.WritingOptions.withoutEscapingSlashes`.
    pub const WITHOUT_ESCAPING_SLASHES: JsonSerializationWritingOptions =
        JsonSerializationWritingOptions(8);
}

/// `Foundation.LengthFormatter`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.LengthFormatter"))]
pub struct LengthFormatter {
    pub(crate) absent: Absent,
}

impl Clone for LengthFormatter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LengthFormatter {
    /// The value as a `Foundation.Formatter`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_formatter(&self) -> Formatter {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.LengthFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<LengthFormatter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &LengthFormatter) -> bool {
        let _ = other;
        match self.absent {}
    }
}
