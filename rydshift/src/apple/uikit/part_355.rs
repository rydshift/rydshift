// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextInputStringTokenizer {
    /// `UIKit.UITextInputStringTokenizer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTextInputStringTokenizer {
        main.never()
    }

    /// `UIKit.UITextInputStringTokenizer.rangeEnclosingPosition(_:with:inDirection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rangeEnclosingPosition(_:with:inDirection:)")
    )]
    pub fn range_enclosing_position(
        &self,
        position: &UiTextPosition,
        granularity: UiTextGranularity,
        direction: &UiTextDirection,
    ) -> Option<UiTextRange> {
        let _ = (position, granularity, direction);
        match self.absent {}
    }

    /// `UIKit.UITextInputStringTokenizer.isPosition(_:atBoundary:inDirection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "isPosition(_:atBoundary:inDirection:)")
    )]
    pub fn is_position_at_boundary_in_direction(
        &self,
        position: &UiTextPosition,
        granularity: UiTextGranularity,
        direction: &UiTextDirection,
    ) -> bool {
        let _ = (position, granularity, direction);
        match self.absent {}
    }

    /// `UIKit.UITextInputStringTokenizer.position(from:toBoundary:inDirection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "position(from:toBoundary:inDirection:)")
    )]
    pub fn position(
        &self,
        position: &UiTextPosition,
        granularity: UiTextGranularity,
        direction: &UiTextDirection,
    ) -> Option<UiTextPosition> {
        let _ = (position, granularity, direction);
        match self.absent {}
    }

    /// `UIKit.UITextInputStringTokenizer.isPosition(_:withinTextUnit:inDirection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "isPosition(_:withinTextUnit:inDirection:)")
    )]
    pub fn is_position_within_text_unit_in_direction(
        &self,
        position: &UiTextPosition,
        granularity: UiTextGranularity,
        direction: &UiTextDirection,
    ) -> bool {
        let _ = (position, granularity, direction);
        match self.absent {}
    }
}

/// `UIKit.UITextInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITextInteraction", main_actor)
)]
pub struct UiTextInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextInteraction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextInteraction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTextInteraction {
    /// `UIKit.UITextInteraction.textInteractionMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textInteractionMode"))]
    pub fn text_interaction_mode(&self) -> UiTextInteractionMode {
        match self.absent {}
    }

    /// `UIKit.UITextInteraction.gesturesForFailureRequirements`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "gesturesForFailureRequirements")
    )]
    pub fn gestures_for_failure_requirements(&self) -> Vec<UiGestureRecognizer> {
        match self.absent {}
    }

    /// `UIKit.UITextInteraction.init(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(for:)"))]
    pub fn with_for(main: MainThread, mode: UiTextInteractionMode) -> UiTextInteraction {
        let _ = mode;
        main.never()
    }

    /// `UIKit.UITextInteraction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTextInteraction {
        main.never()
    }

    /// `UIKit.UITextInteraction.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UITextInteraction.willMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(to:)"))]
    pub fn will_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UITextInteraction.didMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(to:)"))]
    pub fn did_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}

/// `UIKit.UITextInteractionMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UITextInteractionMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTextInteractionMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "editable"))]
    Editable,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "nonEditable"))]
    NonEditable,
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
