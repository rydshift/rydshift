// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UICollectionViewDragDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UICollectionViewDragDelegate", main_actor)
)]
pub struct AnyUiCollectionViewDragDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiCollectionViewDragDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiCollectionViewDragDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiCollectionViewDragDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiCollectionViewDragDelegate {
    /// An object that conforms to `UIKit.UICollectionViewDragDelegate` by `value`'s impl of `UiCollectionViewDragDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiCollectionViewDragDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiCollectionViewDragDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UICollectionViewDragDelegate`, which a type conforms to through an adapter: `AnyUiCollectionViewDragDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UICollectionViewDragDelegate")
)]
pub trait UiCollectionViewDragDelegate: Sized + 'static {
    optional_requirement!("collectionView(_:dragPreviewParametersForItemAt:)" fn collection_view_drag_preview_parameters_for_item_at(&self, main: MainThread, collection_view: UiCollectionView, index_path: IndexPath) -> Option<UiDragPreviewParameters>);
    optional_requirement!("collectionView(_:dragSessionAllowsMoveOperation:)" fn collection_view_drag_session_allows_move_operation(&self, main: MainThread, collection_view: UiCollectionView, session: AnyUiDragSession) -> bool);
    optional_requirement!("collectionView(_:dragSessionDidEnd:)" fn collection_view_drag_session_did_end(&self, main: MainThread, collection_view: UiCollectionView, session: AnyUiDragSession));
    optional_requirement!("collectionView(_:dragSessionIsRestrictedToDraggingApplication:)" fn collection_view_drag_session_is_restricted_to_dragging_application(&self, main: MainThread, collection_view: UiCollectionView, session: AnyUiDragSession) -> bool);
    optional_requirement!("collectionView(_:dragSessionWillBegin:)" fn collection_view_drag_session_will_begin(&self, main: MainThread, collection_view: UiCollectionView, session: AnyUiDragSession));
    optional_requirement!("collectionView(_:itemsForAddingTo:at:point:)" fn collection_view_items_for_adding_to_at_point(&self, main: MainThread, collection_view: UiCollectionView, session: AnyUiDragSession, index_path: IndexPath, point: CgPoint) -> Vec<UiDragItem>);

    /// `UIKit.UICollectionViewDragDelegate.collectionView(_:itemsForBeginning:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:itemsForBeginning:at:)")
    )]
    fn collection_view_items_for_beginning_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        session: AnyUiDragSession,
        index_path: IndexPath,
    ) -> Vec<UiDragItem>;
}

/// `any UIKit.UICollectionViewDropCoordinator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UICollectionViewDropCoordinator", main_actor)
)]
pub struct AnyUiCollectionViewDropCoordinator {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiCollectionViewDropCoordinator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiCollectionViewDropCoordinator {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiCollectionViewDropCoordinator) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any UIKit.UICollectionViewDropDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UICollectionViewDropDelegate", main_actor)
)]
pub struct AnyUiCollectionViewDropDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiCollectionViewDropDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiCollectionViewDropDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiCollectionViewDropDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiCollectionViewDropDelegate {
    /// An object that conforms to `UIKit.UICollectionViewDropDelegate` by `value`'s impl of `UiCollectionViewDropDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiCollectionViewDropDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiCollectionViewDropDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UICollectionViewDropDelegate`, which a type conforms to through an adapter: `AnyUiCollectionViewDropDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UICollectionViewDropDelegate")
)]
pub trait UiCollectionViewDropDelegate: Sized + 'static {
    optional_requirement!("collectionView(_:canHandle:)" fn collection_view_can_handle(&self, main: MainThread, collection_view: UiCollectionView, session: AnyUiDropSession) -> bool);
    optional_requirement!("collectionView(_:dropPreviewParametersForItemAt:)" fn collection_view_drop_preview_parameters_for_item_at(&self, main: MainThread, collection_view: UiCollectionView, index_path: IndexPath) -> Option<UiDragPreviewParameters>);
    optional_requirement!("collectionView(_:dropSessionDidEnd:)" fn collection_view_drop_session_did_end(&self, main: MainThread, collection_view: UiCollectionView, session: AnyUiDropSession));
    optional_requirement!("collectionView(_:dropSessionDidEnter:)" fn collection_view_drop_session_did_enter(&self, main: MainThread, collection_view: UiCollectionView, session: AnyUiDropSession));
    optional_requirement!("collectionView(_:dropSessionDidExit:)" fn collection_view_drop_session_did_exit(&self, main: MainThread, collection_view: UiCollectionView, session: AnyUiDropSession));
    optional_requirement!("collectionView(_:dropSessionDidUpdate:withDestinationIndexPath:)" fn collection_view_drop_session_did_update_with_destination_index_path(&self, main: MainThread, collection_view: UiCollectionView, session: AnyUiDropSession, destination_index_path: Option<IndexPath>) -> UiCollectionViewDropProposal);

    /// `UIKit.UICollectionViewDropDelegate.collectionView(_:performDropWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:performDropWith:)")
    )]
    fn collection_view_perform_drop_with(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        coordinator: AnyUiCollectionViewDropCoordinator,
    );
}
