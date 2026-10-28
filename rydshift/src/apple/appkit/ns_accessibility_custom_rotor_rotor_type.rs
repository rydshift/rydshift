// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSAccessibilityCustomRotor.RotorType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSAccessibilityCustomRotor.RotorType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsAccessibilityCustomRotorRotorType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "custom"))]
    Custom,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "any"))]
    Any,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "annotation"))]
    Annotation,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "boldText"))]
    BoldText,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "heading"))]
    Heading,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "headingLevel1"))]
    HeadingLevel1,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "headingLevel2"))]
    HeadingLevel2,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "headingLevel3"))]
    HeadingLevel3,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "headingLevel4"))]
    HeadingLevel4,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "headingLevel5"))]
    HeadingLevel5,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "headingLevel6"))]
    HeadingLevel6,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "image"))]
    Image,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "italicText"))]
    ItalicText,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "landmark"))]
    Landmark,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "link"))]
    Link,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "list"))]
    List,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "misspelledWord"))]
    MisspelledWord,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "table"))]
    Table,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "textField"))]
    TextField,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "underlinedText"))]
    UnderlinedText,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "visitedLink"))]
    VisitedLink,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "audiograph"))]
    Audiograph,
}

/// `AppKit.NSAccessibilityCustomRotor.SearchDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSAccessibilityCustomRotor.SearchDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsAccessibilityCustomRotorSearchDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "previous"))]
    Previous,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "next"))]
    Next,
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

/// `AppKit.NSAccessibilityElement`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSAccessibilityElement")
)]
pub struct NsAccessibilityElement {
    pub(crate) absent: Absent,
}

impl Clone for NsAccessibilityElement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAccessibilityElement {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSAccessibilityElement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsAccessibilityElement> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsAccessibilityElement) -> bool {
        let _ = other;
        match self.absent {}
    }
}
