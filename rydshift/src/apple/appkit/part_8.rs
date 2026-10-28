// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAccessibilityCustomRotorRotorType {
    /// `AppKit.NSAccessibilityCustomRotor.RotorType.custom`.
    pub const CUSTOM: NsAccessibilityCustomRotorRotorType = NsAccessibilityCustomRotorRotorType(0);

    /// `AppKit.NSAccessibilityCustomRotor.RotorType.any`.
    pub const ANY: NsAccessibilityCustomRotorRotorType = NsAccessibilityCustomRotorRotorType(1);

    /// `AppKit.NSAccessibilityCustomRotor.RotorType.annotation`.
    pub const ANNOTATION: NsAccessibilityCustomRotorRotorType =
        NsAccessibilityCustomRotorRotorType(2);

    /// `AppKit.NSAccessibilityCustomRotor.RotorType.boldText`.
    pub const BOLD_TEXT: NsAccessibilityCustomRotorRotorType =
        NsAccessibilityCustomRotorRotorType(3);

    /// `AppKit.NSAccessibilityCustomRotor.RotorType.heading`.
    pub const HEADING: NsAccessibilityCustomRotorRotorType = NsAccessibilityCustomRotorRotorType(4);

    /// `AppKit.NSAccessibilityCustomRotor.RotorType.headingLevel1`.
    pub const HEADING_LEVEL_1: NsAccessibilityCustomRotorRotorType =
        NsAccessibilityCustomRotorRotorType(5);

    /// `AppKit.NSAccessibilityCustomRotor.RotorType.headingLevel2`.
    pub const HEADING_LEVEL_2: NsAccessibilityCustomRotorRotorType =
        NsAccessibilityCustomRotorRotorType(6);

    /// `AppKit.NSAccessibilityCustomRotor.RotorType.headingLevel3`.
    pub const HEADING_LEVEL_3: NsAccessibilityCustomRotorRotorType =
        NsAccessibilityCustomRotorRotorType(7);

    /// `AppKit.NSAccessibilityCustomRotor.RotorType.headingLevel4`.
    pub const HEADING_LEVEL_4: NsAccessibilityCustomRotorRotorType =
        NsAccessibilityCustomRotorRotorType(8);

    /// `AppKit.NSAccessibilityCustomRotor.RotorType.headingLevel5`.
    pub const HEADING_LEVEL_5: NsAccessibilityCustomRotorRotorType =
        NsAccessibilityCustomRotorRotorType(9);

    /// `AppKit.NSAccessibilityCustomRotor.RotorType.headingLevel6`.
    pub const HEADING_LEVEL_6: NsAccessibilityCustomRotorRotorType =
        NsAccessibilityCustomRotorRotorType(10);

    /// `AppKit.NSAccessibilityCustomRotor.RotorType.image`.
    pub const IMAGE: NsAccessibilityCustomRotorRotorType = NsAccessibilityCustomRotorRotorType(11);

    /// `AppKit.NSAccessibilityCustomRotor.RotorType.italicText`.
    pub const ITALIC_TEXT: NsAccessibilityCustomRotorRotorType =
        NsAccessibilityCustomRotorRotorType(12);

    /// `AppKit.NSAccessibilityCustomRotor.RotorType.landmark`.
    pub const LANDMARK: NsAccessibilityCustomRotorRotorType =
        NsAccessibilityCustomRotorRotorType(13);

    /// `AppKit.NSAccessibilityCustomRotor.RotorType.link`.
    pub const LINK: NsAccessibilityCustomRotorRotorType = NsAccessibilityCustomRotorRotorType(14);

    /// `AppKit.NSAccessibilityCustomRotor.RotorType.list`.
    pub const LIST: NsAccessibilityCustomRotorRotorType = NsAccessibilityCustomRotorRotorType(15);

    /// `AppKit.NSAccessibilityCustomRotor.RotorType.misspelledWord`.
    pub const MISSPELLED_WORD: NsAccessibilityCustomRotorRotorType =
        NsAccessibilityCustomRotorRotorType(16);

    /// `AppKit.NSAccessibilityCustomRotor.RotorType.table`.
    pub const TABLE: NsAccessibilityCustomRotorRotorType = NsAccessibilityCustomRotorRotorType(17);

    /// `AppKit.NSAccessibilityCustomRotor.RotorType.textField`.
    pub const TEXT_FIELD: NsAccessibilityCustomRotorRotorType =
        NsAccessibilityCustomRotorRotorType(18);

    /// `AppKit.NSAccessibilityCustomRotor.RotorType.underlinedText`.
    pub const UNDERLINED_TEXT: NsAccessibilityCustomRotorRotorType =
        NsAccessibilityCustomRotorRotorType(19);

    /// `AppKit.NSAccessibilityCustomRotor.RotorType.visitedLink`.
    pub const VISITED_LINK: NsAccessibilityCustomRotorRotorType =
        NsAccessibilityCustomRotorRotorType(20);

    /// `AppKit.NSAccessibilityCustomRotor.RotorType.audiograph`.
    pub const AUDIOGRAPH: NsAccessibilityCustomRotorRotorType =
        NsAccessibilityCustomRotorRotorType(21);
}

/// `AppKit.NSAccessibilityCustomRotor.SearchDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSAccessibilityCustomRotor.SearchDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsAccessibilityCustomRotorSearchDirection(pub isize);

impl NsAccessibilityCustomRotorSearchDirection {
    /// `AppKit.NSAccessibilityCustomRotor.SearchDirection.previous`.
    pub const PREVIOUS: NsAccessibilityCustomRotorSearchDirection =
        NsAccessibilityCustomRotorSearchDirection(0);

    /// `AppKit.NSAccessibilityCustomRotor.SearchDirection.next`.
    pub const NEXT: NsAccessibilityCustomRotorSearchDirection =
        NsAccessibilityCustomRotorSearchDirection(1);
}

/// `AppKit.NSAccessibilityCustomRotor.SearchParameters`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSAccessibilityCustomRotor.SearchParameters")
)]
pub struct NsAccessibilityCustomRotorSearchParameters {
    pub(crate) absent: Absent,
}

impl Clone for NsAccessibilityCustomRotorSearchParameters {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAccessibilityCustomRotorSearchParameters {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSAccessibilityCustomRotor.SearchParameters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsAccessibilityCustomRotorSearchParameters> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsAccessibilityCustomRotorSearchParameters) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsAccessibilityCustomRotorSearchParameters {
    /// `AppKit.NSAccessibilityCustomRotor.SearchParameters.currentItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentItem"))]
    pub fn current_item(&self) -> Option<NsAccessibilityCustomRotorItemResult> {
        match self.absent {}
    }

    /// Sets `AppKit.NSAccessibilityCustomRotor.SearchParameters.currentItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentItem", set))]
    pub fn set_current_item(&self, value: Option<&NsAccessibilityCustomRotorItemResult>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityCustomRotor.SearchParameters.searchDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchDirection"))]
    pub fn search_direction(&self) -> NsAccessibilityCustomRotorSearchDirection {
        match self.absent {}
    }

    /// Sets `AppKit.NSAccessibilityCustomRotor.SearchParameters.searchDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchDirection", set))]
    pub fn set_search_direction(&self, value: NsAccessibilityCustomRotorSearchDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityCustomRotor.SearchParameters.filterString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "filterString"))]
    pub fn filter_string(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSAccessibilityCustomRotor.SearchParameters.filterString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "filterString", set))]
    pub fn set_filter_string(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityCustomRotor.SearchParameters.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsAccessibilityCustomRotorSearchParameters {
        platform.never()
    }
}
