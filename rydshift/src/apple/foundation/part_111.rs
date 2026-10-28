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
    pub fn with_array_ns_array(platform: Platform, an_array: &NsArray) -> NsArray {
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
    /// `Foundation.NSArray.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains(&self, an_object: &NsObject) -> bool {
        let _ = an_object;
        match self.absent {}
    }

    /// `Foundation.NSArray.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSArray.description(withLocale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "description(withLocale:)"))]
    pub fn description_with_locale(&self, locale: Option<&NsObject>) -> String {
        let _ = locale;
        match self.absent {}
    }

    /// `Foundation.NSArray.description(withLocale:indent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "description(withLocale:indent:)")
    )]
    pub fn description_with_locale_indent(
        &self,
        locale: Option<&NsObject>,
        level: isize,
    ) -> String {
        let _ = (locale, level);
        match self.absent {}
    }

    /// `Foundation.NSArray.index(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(of:)"))]
    pub fn index_of(&self, an_object: &NsObject) -> isize {
        let _ = an_object;
        match self.absent {}
    }

    /// `Foundation.NSArray.index(of:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(of:in:)"))]
    pub fn index_of_in(&self, an_object: &NsObject, range: NsRange) -> isize {
        let _ = (an_object, range);
        match self.absent {}
    }

    /// `Foundation.NSArray.indexOfObjectIdentical(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexOfObjectIdentical(to:)"))]
    pub fn index_of_object_identical_to(&self, an_object: &NsObject) -> isize {
        let _ = an_object;
        match self.absent {}
    }

    /// `Foundation.NSArray.indexOfObjectIdentical(to:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "indexOfObjectIdentical(to:in:)")
    )]
    pub fn index_of_object_identical_to_in(&self, an_object: &NsObject, range: NsRange) -> isize {
        let _ = (an_object, range);
        match self.absent {}
    }

    /// `Foundation.NSArray.isEqual(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEqual(to:)"))]
    pub fn is_equal(&self, other_array: &[&NsObject]) -> bool {
        let _ = other_array;
        match self.absent {}
    }

    /// `Foundation.NSArray.objectEnumerator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "objectEnumerator()"))]
    pub fn object_enumerator(&self) -> NsEnumerator {
        match self.absent {}
    }
}

impl NsArray {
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

    /// `Foundation.NSArray.setValue(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setValue(_:forKey:)"))]
    pub fn set_value(&self, value: Option<&NsObject>, key: &str) {
        let _ = (value, key);
        match self.absent {}
    }
}
