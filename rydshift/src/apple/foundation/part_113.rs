// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsArray {
    /// `Foundation.NSArray.init(object:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(object:)"))]
    pub fn with_object(platform: Platform, an_object: &NsObject) -> NsArray {
        let _ = an_object;
        platform.never()
    }

    /// `Foundation.NSArray.init(array:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(array:)"))]
    pub fn with_array_ns_object(platform: Platform, array: &[&NsObject]) -> NsArray {
        let _ = array;
        platform.never()
    }

    /// `Foundation.NSArray.init(array:copyItems:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(array:copyItems:)"))]
    pub fn with_array_copy_items(platform: Platform, array: &[&NsObject], flag: bool) -> NsArray {
        let _ = (array, flag);
        platform.never()
    }

    /// `Foundation.NSArray.removeObserver(_:fromObjectsAt:forKeyPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeObserver(_:fromObjectsAt:forKeyPath:)")
    )]
    pub fn remove_observer_from_objects_at_for_key_path(
        &self,
        observer: &NsObject,
        indexes: &IndexSet,
        key_path: &str,
    ) {
        let _ = (observer, indexes, key_path);
        match self.absent {}
    }

    /// `Foundation.NSArray.removeObserver(_:forKeyPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeObserver(_:forKeyPath:)")
    )]
    pub fn remove_observer_for_key_path(&self, observer: &NsObject, key_path: &str) {
        let _ = (observer, key_path);
        match self.absent {}
    }

    /// `Foundation.NSArray.pathsMatchingExtensions(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "pathsMatchingExtensions(_:)"))]
    pub fn paths_matching_extensions(&self, filter_types: &[&str]) -> Vec<String> {
        let _ = filter_types;
        match self.absent {}
    }

    /// `Foundation.NSArray.setValue(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setValue(_:forKey:)"))]
    pub fn set_value(&self, value: Option<&NsObject>, key: &str) {
        let _ = (value, key);
        match self.absent {}
    }

    /// `Foundation.NSArray.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSArray.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSAssertionHandler`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSAssertionHandler")
)]
pub struct NsAssertionHandler {
    pub(crate) absent: Absent,
}

impl Clone for NsAssertionHandler {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAssertionHandler {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSAssertionHandler`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsAssertionHandler> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsAssertionHandler) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsAssertionHandler {
    /// `Foundation.NSAssertionHandler.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current"))]
    pub fn current(platform: Platform) -> NsAssertionHandler {
        platform.never()
    }

    /// `Foundation.NSAssertionHandler.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsAssertionHandler {
        platform.never()
    }
}

/// `Foundation.NSAttributedString`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSAttributedString")
)]
pub struct NsAttributedString {
    pub(crate) absent: Absent,
}

impl Clone for NsAttributedString {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAttributedString {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSAttributedString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsAttributedString> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsAttributedString) -> bool {
        let _ = other;
        match self.absent {}
    }
}
