// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
    rydshift_tool::apple(cases = "UIKit.UICollectionViewDropProposal.Intent")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiCollectionViewDropProposalIntent {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unspecified"))]
    Unspecified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "insertAtDestinationIndexPath"))]
    InsertAtDestinationIndexPath,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "insertIntoDestinationIndexPath")
    )]
    InsertIntoDestinationIndexPath,
}

/// `UIKit.UICollectionView.ElementCategory`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UICollectionView.ElementCategory")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiCollectionViewElementCategory {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cell"))]
    Cell,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "supplementaryView"))]
    SupplementaryView,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "decorationView"))]
    DecorationView,
}

/// `UIKit.UICollectionViewFlowLayout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICollectionViewFlowLayout", main_actor)
)]
pub struct UiCollectionViewFlowLayout {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCollectionViewFlowLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCollectionViewFlowLayout {
    /// The value as a `UIKit.UICollectionViewLayout`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_collection_view_layout(&self) -> UiCollectionViewLayout {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICollectionViewFlowLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCollectionViewFlowLayout> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCollectionViewFlowLayout) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCollectionViewFlowLayout {
    /// `UIKit.UICollectionViewFlowLayout.minimumLineSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumLineSpacing"))]
    pub fn minimum_line_spacing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewFlowLayout.minimumLineSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumLineSpacing", set))]
    pub fn set_minimum_line_spacing(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewFlowLayout.minimumInteritemSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumInteritemSpacing"))]
    pub fn minimum_interitem_spacing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewFlowLayout.minimumInteritemSpacing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minimumInteritemSpacing", set)
    )]
    pub fn set_minimum_interitem_spacing(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewFlowLayout.itemSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemSize"))]
    pub fn item_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewFlowLayout.itemSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemSize", set))]
    pub fn set_item_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewFlowLayout.estimatedItemSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "estimatedItemSize"))]
    pub fn estimated_item_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewFlowLayout.estimatedItemSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "estimatedItemSize", set))]
    pub fn set_estimated_item_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewFlowLayout.scrollDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollDirection"))]
    pub fn scroll_direction(&self) -> UiCollectionViewScrollDirection {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewFlowLayout.scrollDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollDirection", set))]
    pub fn set_scroll_direction(&self, value: UiCollectionViewScrollDirection) {
        let _ = value;
        match self.absent {}
    }
}
