// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITableViewDropPlaceholder`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITableViewDropPlaceholder", main_actor)
)]
pub struct UiTableViewDropPlaceholder {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTableViewDropPlaceholder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTableViewDropPlaceholder {
    /// The value as a `UIKit.UITableViewPlaceholder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_table_view_placeholder(&self) -> UiTableViewPlaceholder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITableViewDropPlaceholder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTableViewDropPlaceholder> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTableViewDropPlaceholder) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTableViewDropPlaceholder {
    /// `UIKit.UITableViewDropPlaceholder.init(insertionIndexPath:reuseIdentifier:rowHeight:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(insertionIndexPath:reuseIdentifier:rowHeight:)")
    )]
    pub fn with_insertion_index_path_reuse_identifier_row_height(
        main: MainThread,
        insertion_index_path: &IndexPath,
        reuse_identifier: &str,
        row_height: f64,
    ) -> UiTableViewDropPlaceholder {
        let _ = (insertion_index_path, reuse_identifier, row_height);
        main.never()
    }
}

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
    rydshift_tool::apple(cases = "UIKit.UITableViewDropProposal.Intent")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTableViewDropProposalIntent {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unspecified"))]
    Unspecified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "insertAtDestinationIndexPath"))]
    InsertAtDestinationIndexPath,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "insertIntoDestinationIndexPath")
    )]
    InsertIntoDestinationIndexPath,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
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
