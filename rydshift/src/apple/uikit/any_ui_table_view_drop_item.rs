// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UITableViewDropItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITableViewDropItem", main_actor)
)]
pub struct AnyUiTableViewDropItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTableViewDropItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTableViewDropItem {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTableViewDropItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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

/// `any UIKit.UITableViewDropPlaceholderContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITableViewDropPlaceholderContext", main_actor)
)]
pub struct AnyUiTableViewDropPlaceholderContext {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTableViewDropPlaceholderContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTableViewDropPlaceholderContext {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTableViewDropPlaceholderContext) -> bool {
        let _ = other;
        match self.absent {}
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
