// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsNumber {
    /// `Foundation.NSNumber.decimalValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "decimalValue"))]
    pub fn decimal_value(&self) -> Decimal {
        match self.absent {}
    }

    /// `Foundation.NSNumber.init(range:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(range:)"))]
    pub fn with_range(platform: Platform, range: NsRange) -> NsNumber {
        let _ = range;
        platform.never()
    }

    /// `Foundation.NSNumber.init(nonretainedObject:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nonretainedObject:)"))]
    pub fn with_nonretained_object(platform: Platform, an_object: Option<&NsObject>) -> NsNumber {
        let _ = an_object;
        platform.never()
    }

    /// `Foundation.NSNumber.init(point:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(point:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_point(platform: Platform, point: CgPoint) -> NsNumber {
        let _ = point;
        platform.never()
    }

    /// `Foundation.NSNumber.init(size:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(size:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_size(platform: Platform, size: CgSize) -> NsNumber {
        let _ = size;
        platform.never()
    }

    /// `Foundation.NSNumber.init(rect:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rect:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_rect(platform: Platform, rect: CgRect) -> NsNumber {
        let _ = rect;
        platform.never()
    }

    /// `Foundation.NSNumber.init(edgeInsets:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(edgeInsets:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_edge_insets(platform: Platform, insets: NsEdgeInsets) -> NsNumber {
        let _ = insets;
        platform.never()
    }

    /// `Foundation.NSNumber.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsNumber {
        platform.never()
    }
}

/// `ObjectiveC.NSObject`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "ObjectiveC.NSObject"))]
pub struct NsObject {
    pub(crate) absent: Absent,
}

impl Clone for NsObject {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsObject {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsObject) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsObject {
    /// `ObjectiveC.NSObject.classFallbacksForKeyedArchiver()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "classFallbacksForKeyedArchiver()")
    )]
    pub fn class_fallbacks_for_keyed_archiver(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `ObjectiveC.NSObject.cancelPreviousPerformRequests(withTarget:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "cancelPreviousPerformRequests(withTarget:)")
    )]
    pub fn cancel_previous_perform_requests(platform: Platform, a_target: &NsObject) {
        let _ = a_target;
        platform.never()
    }

    /// `ObjectiveC.NSObject.insertValue(_:at:inPropertyWithKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "insertValue(_:at:inPropertyWithKey:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn insert_value_at_in_property_with_key(&self, value: &NsObject, index: isize, key: &str) {
        let _ = (value, index, key);
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.removeValue(at:fromPropertyWithKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "removeValue(at:fromPropertyWithKey:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn remove_value(&self, index: isize, key: &str) {
        let _ = (index, key);
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.replaceValue(at:inPropertyWithKey:withValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "replaceValue(at:inPropertyWithKey:withValue:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn replace_value(&self, index: isize, key: &str, value: &NsObject) {
        let _ = (index, key, value);
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.insertValue(_:inPropertyWithKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "insertValue(_:inPropertyWithKey:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn insert_value_in_property_with_key(&self, value: &NsObject, key: &str) {
        let _ = (value, key);
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.removeObserver(_:forKeyPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeObserver(_:forKeyPath:)")
    )]
    pub fn remove_observer(&self, observer: &NsObject, key_path: &str) {
        let _ = (observer, key_path);
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.willChangeValue(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willChangeValue(forKey:)"))]
    pub fn will_change_value(&self, key: &str) {
        let _ = key;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.didChangeValue(forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didChangeValue(forKey:)"))]
    pub fn did_change_value(&self, key: &str) {
        let _ = key;
        match self.absent {}
    }

    /// `ObjectiveC.NSObject.willChange(_:valuesAt:forKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "willChange(_:valuesAt:forKey:)")
    )]
    pub fn will_change(&self, change_kind: NsKeyValueChange, indexes: &IndexSet, key: &str) {
        let _ = (change_kind, indexes, key);
        match self.absent {}
    }
}
