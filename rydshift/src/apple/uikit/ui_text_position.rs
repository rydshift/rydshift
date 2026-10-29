// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITextPosition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITextPosition", main_actor)
)]
pub struct UiTextPosition {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextPosition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextPosition {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextPosition> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextPosition) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTextPosition {
    /// `UIKit.UITextPosition.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTextPosition {
        main.never()
    }
}

/// `UIKit.UITextRange`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITextRange", main_actor)
)]
pub struct UiTextRange {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextRange {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextRange {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextRange> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextRange) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTextRange {
    /// `UIKit.UITextRange.isEmpty`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEmpty"))]
    pub fn is_empty(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UITextRange.start`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "start"))]
    pub fn start(&self) -> UiTextPosition {
        match self.absent {}
    }

    /// `UIKit.UITextRange.end`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "end"))]
    pub fn end(&self) -> UiTextPosition {
        match self.absent {}
    }

    /// `UIKit.UITextRange.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTextRange {
        main.never()
    }
}

/// `UIKit.UITextSearchFoundTextStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITextSearchFoundTextStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTextSearchFoundTextStyle(pub isize);

impl UiTextSearchFoundTextStyle {
    /// `UIKit.UITextSearchFoundTextStyle.normal`.
    pub const NORMAL: UiTextSearchFoundTextStyle = UiTextSearchFoundTextStyle(0);

    /// `UIKit.UITextSearchFoundTextStyle.found`.
    pub const FOUND: UiTextSearchFoundTextStyle = UiTextSearchFoundTextStyle(1);

    /// `UIKit.UITextSearchFoundTextStyle.highlighted`.
    pub const HIGHLIGHTED: UiTextSearchFoundTextStyle = UiTextSearchFoundTextStyle(2);
}

/// `UIKit.UITextSearchOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITextSearchOptions", main_actor)
)]
pub struct UiTextSearchOptions {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextSearchOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextSearchOptions {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextSearchOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextSearchOptions> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextSearchOptions) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTextSearchOptions {
    /// `UIKit.UITextSearchOptions.wordMatchMethod`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wordMatchMethod"))]
    pub fn word_match_method(&self) -> UiTextSearchOptionsWordMatchMethod {
        match self.absent {}
    }

    /// `UIKit.UITextSearchOptions.stringCompareOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stringCompareOptions"))]
    pub fn string_compare_options(&self) -> NsStringCompareOptions {
        match self.absent {}
    }

    /// `UIKit.UITextSearchOptions.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTextSearchOptions {
        main.never()
    }
}

/// `UIKit.UITextSearchOptions.WordMatchMethod`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITextSearchOptions.WordMatchMethod")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTextSearchOptionsWordMatchMethod(pub isize);

impl UiTextSearchOptionsWordMatchMethod {
    /// `UIKit.UITextSearchOptions.WordMatchMethod.contains`.
    pub const CONTAINS: UiTextSearchOptionsWordMatchMethod = UiTextSearchOptionsWordMatchMethod(0);

    /// `UIKit.UITextSearchOptions.WordMatchMethod.startsWith`.
    pub const STARTS_WITH: UiTextSearchOptionsWordMatchMethod =
        UiTextSearchOptionsWordMatchMethod(1);

    /// `UIKit.UITextSearchOptions.WordMatchMethod.fullWord`.
    pub const FULL_WORD: UiTextSearchOptionsWordMatchMethod = UiTextSearchOptionsWordMatchMethod(2);
}
