// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UICollectionViewDropItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UICollectionViewDropItem", main_actor)
)]
pub struct AnyUiCollectionViewDropItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiCollectionViewDropItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiCollectionViewDropItem {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiCollectionViewDropItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UICollectionViewDropPlaceholder`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICollectionViewDropPlaceholder", main_actor)
)]
pub struct UiCollectionViewDropPlaceholder {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCollectionViewDropPlaceholder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCollectionViewDropPlaceholder {
    /// The value as a `UIKit.UICollectionViewPlaceholder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_collection_view_placeholder(&self) -> UiCollectionViewPlaceholder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICollectionViewDropPlaceholder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCollectionViewDropPlaceholder> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCollectionViewDropPlaceholder) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCollectionViewDropPlaceholder {
    /// `UIKit.UICollectionViewDropPlaceholder.init(insertionIndexPath:reuseIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(insertionIndexPath:reuseIdentifier:)")
    )]
    pub fn with_insertion_index_path_reuse_identifier(
        main: MainThread,
        insertion_index_path: &IndexPath,
        reuse_identifier: &str,
    ) -> UiCollectionViewDropPlaceholder {
        let _ = (insertion_index_path, reuse_identifier);
        main.never()
    }
}

/// `any UIKit.UICollectionViewDropPlaceholderContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UICollectionViewDropPlaceholderContext", main_actor)
)]
pub struct AnyUiCollectionViewDropPlaceholderContext {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiCollectionViewDropPlaceholderContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiCollectionViewDropPlaceholderContext {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiCollectionViewDropPlaceholderContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UICollectionViewDropProposal`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICollectionViewDropProposal", main_actor)
)]
pub struct UiCollectionViewDropProposal {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCollectionViewDropProposal {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCollectionViewDropProposal {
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

    /// The value, where `object` is a `UIKit.UICollectionViewDropProposal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCollectionViewDropProposal> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCollectionViewDropProposal) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCollectionViewDropProposal {
    /// `UIKit.UICollectionViewDropProposal.init(operation:intent:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(operation:intent:)"))]
    pub fn with_operation_intent(
        main: MainThread,
        operation: UiDropOperation,
        intent: UiCollectionViewDropProposalIntent,
    ) -> UiCollectionViewDropProposal {
        let _ = (operation, intent);
        main.never()
    }

    /// `UIKit.UICollectionViewDropProposal.intent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intent"))]
    pub fn intent(&self) -> UiCollectionViewDropProposalIntent {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewDropProposal.init(operation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(operation:)"))]
    pub fn with_operation(
        main: MainThread,
        operation: UiDropOperation,
    ) -> UiCollectionViewDropProposal {
        let _ = operation;
        main.never()
    }
}

/// `UIKit.UICollectionViewDropProposal.Intent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UICollectionViewDropProposal.Intent")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiCollectionViewDropProposalIntent(pub isize);

impl UiCollectionViewDropProposalIntent {
    /// `UIKit.UICollectionViewDropProposal.Intent.unspecified`.
    pub const UNSPECIFIED: UiCollectionViewDropProposalIntent =
        UiCollectionViewDropProposalIntent(0);

    /// `UIKit.UICollectionViewDropProposal.Intent.insertAtDestinationIndexPath`.
    pub const INSERT_AT_DESTINATION_INDEX_PATH: UiCollectionViewDropProposalIntent =
        UiCollectionViewDropProposalIntent(1);

    /// `UIKit.UICollectionViewDropProposal.Intent.insertIntoDestinationIndexPath`.
    pub const INSERT_INTO_DESTINATION_INDEX_PATH: UiCollectionViewDropProposalIntent =
        UiCollectionViewDropProposalIntent(2);
}
