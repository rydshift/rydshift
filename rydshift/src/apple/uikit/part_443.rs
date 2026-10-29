// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AnyUiTextSelectionDisplayInteractionDelegate {
    /// An object that conforms to `UIKit.UITextSelectionDisplayInteractionDelegate` by `value`'s impl of `UiTextSelectionDisplayInteractionDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiTextSelectionDisplayInteractionDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiTextSelectionDisplayInteractionDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UITextSelectionDisplayInteractionDelegate`, which a type conforms to through an adapter: `AnyUiTextSelectionDisplayInteractionDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UITextSelectionDisplayInteractionDelegate")
)]
pub trait UiTextSelectionDisplayInteractionDelegate: Sized + 'static {
    /// `UIKit.UITextSelectionDisplayInteractionDelegate.selectionContainerViewBelowText(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "selectionContainerViewBelowText(for:)")
    )]
    fn selection_container_view_below_text(
        &self,
        main: MainThread,
        interaction: UiTextSelectionDisplayInteraction,
    ) -> Option<UiView> {
        let _ = interaction;
        main.never()
    }
}

/// `any UIKit.UITextSelectionHandleView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITextSelectionHandleView", main_actor)
)]
pub struct AnyUiTextSelectionHandleView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTextSelectionHandleView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTextSelectionHandleView {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTextSelectionHandleView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any UIKit.UITextSelectionHighlightView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITextSelectionHighlightView", main_actor)
)]
pub struct AnyUiTextSelectionHighlightView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTextSelectionHighlightView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTextSelectionHighlightView {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTextSelectionHighlightView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UITextSmartDashesType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTextSmartDashesType(pub isize);

impl UiTextSmartDashesType {
    /// `UIKit.UITextSmartDashesType.default`.
    pub const DEFAULT: UiTextSmartDashesType = UiTextSmartDashesType(0);

    /// `UIKit.UITextSmartDashesType.no`.
    pub const NO: UiTextSmartDashesType = UiTextSmartDashesType(1);

    /// `UIKit.UITextSmartDashesType.yes`.
    pub const YES: UiTextSmartDashesType = UiTextSmartDashesType(2);
}

/// `UIKit.UITextSmartInsertDeleteType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITextSmartInsertDeleteType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTextSmartInsertDeleteType(pub isize);

impl UiTextSmartInsertDeleteType {
    /// `UIKit.UITextSmartInsertDeleteType.default`.
    pub const DEFAULT: UiTextSmartInsertDeleteType = UiTextSmartInsertDeleteType(0);

    /// `UIKit.UITextSmartInsertDeleteType.no`.
    pub const NO: UiTextSmartInsertDeleteType = UiTextSmartInsertDeleteType(1);

    /// `UIKit.UITextSmartInsertDeleteType.yes`.
    pub const YES: UiTextSmartInsertDeleteType = UiTextSmartInsertDeleteType(2);
}

/// `UIKit.UITextSmartQuotesType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UITextSmartQuotesType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTextSmartQuotesType(pub isize);
