// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextInteractionMode {
    /// `UIKit.UITextInteractionMode.editable`.
    pub const EDITABLE: UiTextInteractionMode = UiTextInteractionMode(0);

    /// `UIKit.UITextInteractionMode.nonEditable`.
    pub const NON_EDITABLE: UiTextInteractionMode = UiTextInteractionMode(1);
}

/// `UIKit.UITextItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UITextItem", main_actor))]
pub struct UiTextItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTextItem {
    /// `UIKit.UITextItem.range`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "range"))]
    pub fn range(&self) -> NsRange {
        match self.absent {}
    }
}

/// `UIKit.UITextItem.MenuConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITextItem.MenuConfiguration", main_actor)
)]
pub struct UiTextItemMenuConfiguration {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextItemMenuConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextItemMenuConfiguration {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextItem.MenuConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextItemMenuConfiguration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextItemMenuConfiguration) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UITextLayoutDirection`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UITextLayoutDirection"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTextLayoutDirection(pub isize);

impl UiTextLayoutDirection {
    /// `UIKit.UITextLayoutDirection.right`.
    pub const RIGHT: UiTextLayoutDirection = UiTextLayoutDirection(2);

    /// `UIKit.UITextLayoutDirection.left`.
    pub const LEFT: UiTextLayoutDirection = UiTextLayoutDirection(3);

    /// `UIKit.UITextLayoutDirection.up`.
    pub const UP: UiTextLayoutDirection = UiTextLayoutDirection(4);

    /// `UIKit.UITextLayoutDirection.down`.
    pub const DOWN: UiTextLayoutDirection = UiTextLayoutDirection(5);
}

/// `UIKit.UITextLoupeSession`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITextLoupeSession", main_actor)
)]
pub struct UiTextLoupeSession {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextLoupeSession {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextLoupeSession {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextLoupeSession`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextLoupeSession> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextLoupeSession) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTextLoupeSession {
    /// `UIKit.UITextLoupeSession.begin(at:fromSelectionWidgetView:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "begin(at:fromSelectionWidgetView:in:)")
    )]
    pub fn begin(
        main: MainThread,
        point: CgPoint,
        selection_widget: Option<&UiView>,
        interaction_view: &UiView,
    ) -> Option<UiTextLoupeSession> {
        let _ = (point, selection_widget, interaction_view);
        main.never()
    }

    /// `UIKit.UITextLoupeSession.move(to:withCaretRect:trackingCaret:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "move(to:withCaretRect:trackingCaret:)")
    )]
    pub fn move_(&self, point: CgPoint, caret_rect: CgRect, tracks_caret: bool) {
        let _ = (point, caret_rect, tracks_caret);
        match self.absent {}
    }

    /// `UIKit.UITextLoupeSession.invalidate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidate()"))]
    pub fn invalidate(&self) {
        match self.absent {}
    }

    /// `UIKit.UITextLoupeSession.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTextLoupeSession {
        main.never()
    }
}

/// `UIKit.UITextMathExpressionCompletionType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITextMathExpressionCompletionType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTextMathExpressionCompletionType(pub isize);

impl UiTextMathExpressionCompletionType {
    /// `UIKit.UITextMathExpressionCompletionType.default`.
    pub const DEFAULT: UiTextMathExpressionCompletionType = UiTextMathExpressionCompletionType(0);

    /// `UIKit.UITextMathExpressionCompletionType.no`.
    pub const NO: UiTextMathExpressionCompletionType = UiTextMathExpressionCompletionType(1);

    /// `UIKit.UITextMathExpressionCompletionType.yes`.
    pub const YES: UiTextMathExpressionCompletionType = UiTextMathExpressionCompletionType(2);
}
