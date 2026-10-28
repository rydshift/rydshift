// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiLayoutPriority {
    /// `UIKit.UILayoutPriority.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: f32) -> UiLayoutPriority {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UILayoutPriority.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: f32) -> UiLayoutPriority {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UILayoutPriority.required`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "required"))]
    pub fn required(platform: Platform) -> UiLayoutPriority {
        platform.never()
    }

    /// `UIKit.UILayoutPriority.defaultHigh`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultHigh"))]
    pub fn default_high(platform: Platform) -> UiLayoutPriority {
        platform.never()
    }

    /// `UIKit.UILayoutPriority.dragThatCanResizeScene`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "dragThatCanResizeScene")
    )]
    pub fn drag_that_can_resize_scene(platform: Platform) -> UiLayoutPriority {
        platform.never()
    }

    /// `UIKit.UILayoutPriority.sceneSizeStayPut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sceneSizeStayPut"))]
    pub fn scene_size_stay_put(platform: Platform) -> UiLayoutPriority {
        platform.never()
    }

    /// `UIKit.UILayoutPriority.dragThatCannotResizeScene`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "dragThatCannotResizeScene")
    )]
    pub fn drag_that_cannot_resize_scene(platform: Platform) -> UiLayoutPriority {
        platform.never()
    }

    /// `UIKit.UILayoutPriority.defaultLow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultLow"))]
    pub fn default_low(platform: Platform) -> UiLayoutPriority {
        platform.never()
    }

    /// `UIKit.UILayoutPriority.fittingSizeLevel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fittingSizeLevel"))]
    pub fn fitting_size_level(platform: Platform) -> UiLayoutPriority {
        platform.never()
    }
}

/// `UIKit.UILegibilityWeight`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UILegibilityWeight"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiLegibilityWeight {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unspecified"))]
    Unspecified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "regular"))]
    Regular,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bold"))]
    Bold,
}

/// `UIKit.UILetterformAwareSizingRule`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UILetterformAwareSizingRule")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiLetterformAwareSizingRule {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "typographic"))]
    Typographic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "oversize"))]
    Oversize,
}

/// `UIKit.UILexicon`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UILexicon", main_actor))]
pub struct UiLexicon {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiLexicon {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiLexicon {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UILexicon`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiLexicon> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiLexicon) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiLexicon {
    /// `UIKit.UILexicon.entries`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "entries"))]
    pub fn entries(&self) -> Vec<UiLexiconEntry> {
        match self.absent {}
    }

    /// `UIKit.UILexicon.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiLexicon {
        main.never()
    }
}

/// `UIKit.UILexiconEntry`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UILexiconEntry", main_actor)
)]
pub struct UiLexiconEntry {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiLexiconEntry {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiLexiconEntry {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UILexiconEntry`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiLexiconEntry> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiLexiconEntry) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiLexiconEntry {
    /// `UIKit.UILexiconEntry.documentText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentText"))]
    pub fn document_text(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UILexiconEntry.userInput`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "userInput"))]
    pub fn user_input(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UILexiconEntry.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiLexiconEntry {
        main.never()
    }
}

/// `UIKit.UIListContentConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIListContentConfiguration")
)]
pub struct UiListContentConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for UiListContentConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
