// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSSecureUnarchiveFromDataTransformer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSSecureUnarchiveFromDataTransformer")
)]
pub struct NsSecureUnarchiveFromDataTransformer {
    pub(crate) absent: Absent,
}

impl Clone for NsSecureUnarchiveFromDataTransformer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsSecureUnarchiveFromDataTransformer {
    /// The value as a `Foundation.ValueTransformer`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_value_transformer(&self) -> ValueTransformer {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSSecureUnarchiveFromDataTransformer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSecureUnarchiveFromDataTransformer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSecureUnarchiveFromDataTransformer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsSecureUnarchiveFromDataTransformer {
    /// `Foundation.NSSecureUnarchiveFromDataTransformer.init(forName:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forName:)"))]
    pub fn with_for_name(
        platform: Platform,
        name: &NsValueTransformerName,
    ) -> Option<NsSecureUnarchiveFromDataTransformer> {
        let _ = name;
        platform.never()
    }

    /// `Foundation.NSSecureUnarchiveFromDataTransformer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsSecureUnarchiveFromDataTransformer {
        platform.never()
    }
}

/// `Foundation.NSSet`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSSet"))]
pub struct NsSet {
    pub(crate) absent: Absent,
}

impl Clone for NsSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsSet {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSSet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSet> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSet) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsSet {
    /// `Foundation.NSSet.makeIterator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeIterator()"))]
    pub fn make_iterator(&self) -> NsFastEnumerationIterator {
        match self.absent {}
    }

    /// `Foundation.NSSet.underestimatedCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "underestimatedCount"))]
    pub fn underestimated_count(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSSet.init(set:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(set:)"))]
    pub fn with_set(platform: Platform, an_set: &NsSet) -> NsSet {
        let _ = an_set;
        platform.never()
    }

    /// `Foundation.NSSet.removeObserver(_:forKeyPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeObserver(_:forKeyPath:)")
    )]
    pub fn remove_observer(&self, observer: &NsObject, key_path: &str) {
        let _ = (observer, key_path);
        match self.absent {}
    }

    /// `Foundation.NSSet.count`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "count"))]
    pub fn count(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSSet.objectEnumerator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "objectEnumerator()"))]
    pub fn object_enumerator(&self) -> NsEnumerator {
        match self.absent {}
    }

    /// `Foundation.NSSet.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsSet {
        platform.never()
    }

    /// `Foundation.NSSet.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsSet> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSSet.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains(&self, an_object: &NsObject) -> bool {
        let _ = an_object;
        match self.absent {}
    }

    /// `Foundation.NSSet.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }
}

impl NsSet {
    /// `Foundation.NSSet.description(withLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "description(withLocale:)"))]
    pub fn description_with_locale(&self, locale: Option<&NsObject>) -> String {
        let _ = locale;
        match self.absent {}
    }

    /// `Foundation.NSSet.init(object:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(object:)"))]
    pub fn with_object(platform: Platform, object: &NsObject) -> NsSet {
        let _ = object;
        platform.never()
    }

    /// `Foundation.NSSet.init(array:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(array:)"))]
    pub fn with_array(platform: Platform, array: &[&NsObject]) -> NsSet {
        let _ = array;
        platform.never()
    }

    /// `Foundation.NSSet.setValue(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setValue(_:forKey:)"))]
    pub fn set_value(&self, value: Option<&NsObject>, key: &str) {
        let _ = (value, key);
        match self.absent {}
    }

    /// `Foundation.NSSet.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSSet.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}
