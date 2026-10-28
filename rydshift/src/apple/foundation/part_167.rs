// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsOrderedSet {
    /// `Foundation.NSOrderedSet.reverseObjectEnumerator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reverseObjectEnumerator()"))]
    pub fn reverse_object_enumerator(&self) -> NsEnumerator {
        match self.absent {}
    }

    /// `Foundation.NSOrderedSet.reversed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "reversed"))]
    pub fn reversed(&self) -> NsOrderedSet {
        match self.absent {}
    }

    /// `Foundation.NSOrderedSet.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSOrderedSet.init(orderedSet:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(orderedSet:)"))]
    pub fn with_ordered_set(platform: Platform, set: &NsOrderedSet) -> NsOrderedSet {
        let _ = set;
        platform.never()
    }

    /// `Foundation.NSOrderedSet.init(orderedSet:copyItems:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(orderedSet:copyItems:)"))]
    pub fn with_ordered_set_copy_items(
        platform: Platform,
        set: &NsOrderedSet,
        flag: bool,
    ) -> NsOrderedSet {
        let _ = (set, flag);
        platform.never()
    }

    /// `Foundation.NSOrderedSet.init(orderedSet:range:copyItems:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(orderedSet:range:copyItems:)")
    )]
    pub fn with_ordered_set_range_copy_items(
        platform: Platform,
        set: &NsOrderedSet,
        range: NsRange,
        flag: bool,
    ) -> NsOrderedSet {
        let _ = (set, range, flag);
        platform.never()
    }

    /// `Foundation.NSOrderedSet.removeObserver(_:forKeyPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeObserver(_:forKeyPath:)")
    )]
    pub fn remove_observer(&self, observer: &NsObject, key_path: &str) {
        let _ = (observer, key_path);
        match self.absent {}
    }
}

/// `Foundation.NSOrthography`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSOrthography"))]
pub struct NsOrthography {
    absent: Absent,
}

impl Clone for NsOrthography {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsOrthography {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSOrthography`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsOrthography> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsOrthography) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsOrthography {
    /// `Foundation.NSOrthography.dominantScript`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dominantScript"))]
    pub fn dominant_script(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSOrthography.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsOrthography> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSOrthography.languages(forScript:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "languages(forScript:)"))]
    pub fn languages(&self, script: &str) -> Option<Vec<String>> {
        let _ = script;
        match self.absent {}
    }

    /// `Foundation.NSOrthography.dominantLanguage(forScript:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dominantLanguage(forScript:)")
    )]
    pub fn dominant_language_for_script(&self, script: &str) -> Option<String> {
        let _ = script;
        match self.absent {}
    }

    /// `Foundation.NSOrthography.dominantLanguage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dominantLanguage"))]
    pub fn dominant_language(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSOrthography.allScripts`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allScripts"))]
    pub fn all_scripts(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSOrthography.allLanguages`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allLanguages"))]
    pub fn all_languages(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSOrthography.defaultOrthography(forLanguage:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "defaultOrthography(forLanguage:)")
    )]
    pub fn default_orthography(platform: Platform, language: &str) -> NsOrthography {
        let _ = language;
        platform.never()
    }

    /// `Foundation.NSOrthography.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsOrthography {
        platform.never()
    }
}

/// `Foundation.NSPersonNameComponents`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSPersonNameComponents")
)]
pub struct NsPersonNameComponents {
    absent: Absent,
}

impl Clone for NsPersonNameComponents {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPersonNameComponents {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSPersonNameComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPersonNameComponents> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPersonNameComponents) -> bool {
        let _ = other;
        match self.absent {}
    }
}
