// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITextSelectionRect`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITextSelectionRect", main_actor)
)]
pub struct UiTextSelectionRect {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextSelectionRect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextSelectionRect {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextSelectionRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextSelectionRect> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextSelectionRect) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTextSelectionRect {
    /// `UIKit.UITextSelectionRect.rect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rect"))]
    pub fn rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.UITextSelectionRect.writingDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "writingDirection"))]
    pub fn writing_direction(&self) -> NsWritingDirection {
        match self.absent {}
    }

    /// `UIKit.UITextSelectionRect.containsStart`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "containsStart"))]
    pub fn contains_start(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UITextSelectionRect.containsEnd`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "containsEnd"))]
    pub fn contains_end(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UITextSelectionRect.isVertical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVertical"))]
    pub fn is_vertical(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UITextSelectionRect.transform`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transform"))]
    pub fn transform(&self) -> CgAffineTransform {
        match self.absent {}
    }

    /// `UIKit.UITextSelectionRect.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTextSelectionRect {
        main.never()
    }
}

/// `UIKit.UITextSmartDashesType`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UITextSmartDashesType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTextSmartDashesType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "no"))]
    No,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "yes"))]
    Yes,
}

/// `UIKit.UITextSmartInsertDeleteType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITextSmartInsertDeleteType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTextSmartInsertDeleteType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "no"))]
    No,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "yes"))]
    Yes,
}

/// `UIKit.UITextSmartQuotesType`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UITextSmartQuotesType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTextSmartQuotesType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "no"))]
    No,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "yes"))]
    Yes,
}

/// `UIKit.UITextSpellCheckingType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITextSpellCheckingType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTextSpellCheckingType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "no"))]
    No,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "yes"))]
    Yes,
}

/// `UIKit.UITextStorageDirection`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UITextStorageDirection"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTextStorageDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "forward"))]
    Forward,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "backward"))]
    Backward,
}

/// `UIKit.UITextView`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UITextView", main_actor))]
pub struct UiTextView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextView {
    /// The value as a `UIKit.UIScrollView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_scroll_view(&self) -> UiScrollView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextView) -> bool {
        let _ = other;
        match self.absent {}
    }
}
