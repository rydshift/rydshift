// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITextMathExpressionCompletionType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITextMathExpressionCompletionType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTextMathExpressionCompletionType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "no"))]
    No,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "yes"))]
    Yes,
}

/// `UIKit.UITextPlaceholder`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITextPlaceholder", main_actor)
)]
pub struct UiTextPlaceholder {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextPlaceholder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextPlaceholder {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextPlaceholder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextPlaceholder> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextPlaceholder) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTextPlaceholder {
    /// `UIKit.UITextPlaceholder.rects`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rects"))]
    pub fn rects(&self) -> Vec<UiTextSelectionRect> {
        match self.absent {}
    }

    /// `UIKit.UITextPlaceholder.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTextPlaceholder {
        main.never()
    }
}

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
    rydshift_tool::apple(cases = "UIKit.UITextSearchFoundTextStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTextSearchFoundTextStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "normal"))]
    Normal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "found"))]
    Found,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "highlighted"))]
    Highlighted,
}
