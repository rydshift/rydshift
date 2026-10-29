// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITableViewDropProposal`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITableViewDropProposal", main_actor)
)]
pub struct UiTableViewDropProposal {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTableViewDropProposal {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTableViewDropProposal {
    /// The value as a `UIKit.UIDropProposal`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_drop_proposal(&self) -> UiDropProposal {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITableViewDropProposal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTableViewDropProposal> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTableViewDropProposal) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTableViewDropProposal {
    /// `UIKit.UITableViewDropProposal.init(operation:intent:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(operation:intent:)"))]
    pub fn with_operation_intent(
        main: MainThread,
        operation: UiDropOperation,
        intent: UiTableViewDropProposalIntent,
    ) -> UiTableViewDropProposal {
        let _ = (operation, intent);
        main.never()
    }

    /// `UIKit.UITableViewDropProposal.intent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intent"))]
    pub fn intent(&self) -> UiTableViewDropProposalIntent {
        match self.absent {}
    }

    /// `UIKit.UITableViewDropProposal.init(operation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(operation:)"))]
    pub fn with_operation(main: MainThread, operation: UiDropOperation) -> UiTableViewDropProposal {
        let _ = operation;
        main.never()
    }
}

/// `UIKit.UITableViewDropProposal.Intent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITableViewDropProposal.Intent")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTableViewDropProposalIntent(pub isize);

impl UiTableViewDropProposalIntent {
    /// `UIKit.UITableViewDropProposal.Intent.unspecified`.
    pub const UNSPECIFIED: UiTableViewDropProposalIntent = UiTableViewDropProposalIntent(0);

    /// `UIKit.UITableViewDropProposal.Intent.insertAtDestinationIndexPath`.
    pub const INSERT_AT_DESTINATION_INDEX_PATH: UiTableViewDropProposalIntent =
        UiTableViewDropProposalIntent(1);

    /// `UIKit.UITableViewDropProposal.Intent.insertIntoDestinationIndexPath`.
    pub const INSERT_INTO_DESTINATION_INDEX_PATH: UiTableViewDropProposalIntent =
        UiTableViewDropProposalIntent(2);

    /// `UIKit.UITableViewDropProposal.Intent.automatic`.
    pub const AUTOMATIC: UiTableViewDropProposalIntent = UiTableViewDropProposalIntent(3);
}

/// `UIKit.UITableViewFocusUpdateContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITableViewFocusUpdateContext", main_actor)
)]
pub struct UiTableViewFocusUpdateContext {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTableViewFocusUpdateContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTableViewFocusUpdateContext {
    /// The value as a `UIKit.UIFocusUpdateContext`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_focus_update_context(&self) -> UiFocusUpdateContext {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITableViewFocusUpdateContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTableViewFocusUpdateContext> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTableViewFocusUpdateContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTableViewFocusUpdateContext {
    /// `UIKit.UITableViewFocusUpdateContext.previouslyFocusedIndexPath`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "previouslyFocusedIndexPath")
    )]
    pub fn previously_focused_index_path(&self) -> Option<IndexPath> {
        match self.absent {}
    }

    /// `UIKit.UITableViewFocusUpdateContext.nextFocusedIndexPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nextFocusedIndexPath"))]
    pub fn next_focused_index_path(&self) -> Option<IndexPath> {
        match self.absent {}
    }

    /// `UIKit.UITableViewFocusUpdateContext.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTableViewFocusUpdateContext {
        main.never()
    }
}

/// `UIKit.UITableViewHeaderFooterView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITableViewHeaderFooterView", main_actor)
)]
pub struct UiTableViewHeaderFooterView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTableViewHeaderFooterView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTableViewHeaderFooterView {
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

    /// The value, where `object` is a `UIKit.UITableViewHeaderFooterView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTableViewHeaderFooterView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTableViewHeaderFooterView) -> bool {
        let _ = other;
        match self.absent {}
    }
}
