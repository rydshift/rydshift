// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsArray {
    /// `Foundation.NSArray.makeIterator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeIterator()"))]
    pub fn make_iterator(&self) -> NsFastEnumerationIterator {
        match self.absent {}
    }

    /// `Foundation.NSArray.underestimatedCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "underestimatedCount"))]
    pub fn underestimated_count(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSArray.init(array:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(array:)"))]
    pub fn with_array(platform: Platform, an_array: &NsArray) -> NsArray {
        let _ = an_array;
        platform.never()
    }

    /// `Foundation.NSArray.pathsMatchingExtensions(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "pathsMatchingExtensions(_:)"))]
    pub fn paths_matching_extensions(&self, filter_types: &[&str]) -> Vec<String> {
        let _ = filter_types;
        match self.absent {}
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

    /// `Foundation.NSArray.count`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "count"))]
    pub fn count(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSArray.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsArray {
        platform.never()
    }

    /// `Foundation.NSArray.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsArray> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSArray.componentsJoined(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "componentsJoined(by:)"))]
    pub fn components_joined(&self, separator: &str) -> String {
        let _ = separator;
        match self.absent {}
    }
}

impl NsArray {
    /// `Foundation.NSArray.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSArray.objectEnumerator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "objectEnumerator()"))]
    pub fn object_enumerator(&self) -> NsEnumerator {
        match self.absent {}
    }

    /// `Foundation.NSArray.reverseObjectEnumerator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reverseObjectEnumerator()"))]
    pub fn reverse_object_enumerator(&self) -> NsEnumerator {
        match self.absent {}
    }

    /// `Foundation.NSArray.sortedArrayHint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sortedArrayHint"))]
    pub fn sorted_array_hint(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `Foundation.NSArray.write(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "write(to:)", throws))]
    pub fn write(&self, url: &Url) -> Result<(), Error> {
        let _ = url;
        match self.absent {}
    }
}

/// `Foundation.NSAssertionHandler`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSAssertionHandler")
)]
pub struct NsAssertionHandler {
    absent: Absent,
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
    absent: Absent,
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
