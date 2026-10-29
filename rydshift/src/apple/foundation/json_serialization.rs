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

/// `Foundation.KeyPathComparator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.KeyPathComparator")
)]
pub struct KeyPathComparator<Compared> {
    pub(crate) absent: Absent,
    compared: PhantomData<Compared>,
}

impl<Compared> Clone for KeyPathComparator<Compared> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.compared;
        match self.absent {}
    }
}

impl<Compared> KeyPathComparator<Compared> {
    /// `Foundation.KeyPathComparator.order`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "order"))]
    pub fn order(&self) -> SortOrder {
        match self.absent {}
    }

    /// Sets `Foundation.KeyPathComparator.order`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "order", set))]
    pub fn set_order(&mut self, value: SortOrder) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.KeyPathComparator.compare(_:_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:_:)"))]
    pub fn compare(&self, lhs: Compared, rhs: Compared) -> ComparisonResult
    where
        Compared: Copy,
    {
        let _ = (lhs, rhs);
        match self.absent {}
    }

    /// `Foundation.KeyPathComparator.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}
