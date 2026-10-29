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
    /// `UIKit.UICollectionViewDragDelegate.collectionView(_:dragPreviewParametersForItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:dragPreviewParametersForItemAt:)")
    )]
    fn collection_view_drag_preview_parameters_for_item_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        index_path: IndexPath,
    ) -> Option<UiDragPreviewParameters> {
        let _ = (collection_view, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewDragDelegate.collectionView(_:dragSessionAllowsMoveOperation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:dragSessionAllowsMoveOperation:)")
    )]
    fn collection_view_drag_session_allows_move_operation(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        session: AnyUiDragSession,
    ) -> bool {
        let _ = (collection_view, session);
        main.never()
    }

    /// `UIKit.UICollectionViewDragDelegate.collectionView(_:dragSessionDidEnd:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:dragSessionDidEnd:)")
    )]
    fn collection_view_drag_session_did_end(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        session: AnyUiDragSession,
    ) {
        let _ = (collection_view, session);
        main.never()
    }

    /// `UIKit.UICollectionViewDragDelegate.collectionView(_:dragSessionIsRestrictedToDraggingApplication:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collectionView(_:dragSessionIsRestrictedToDraggingApplication:)"
        )
    )]
    fn collection_view_drag_session_is_restricted_to_dragging_application(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        session: AnyUiDragSession,
    ) -> bool {
        let _ = (collection_view, session);
        main.never()
    }

    /// `UIKit.UICollectionViewDragDelegate.collectionView(_:dragSessionWillBegin:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:dragSessionWillBegin:)")
    )]
    fn collection_view_drag_session_will_begin(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        session: AnyUiDragSession,
    ) {
        let _ = (collection_view, session);
        main.never()
    }

    /// `UIKit.UICollectionViewDragDelegate.collectionView(_:itemsForAddingTo:at:point:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:itemsForAddingTo:at:point:)")
    )]
    fn collection_view_items_for_adding_to_at_point(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        session: AnyUiDragSession,
        index_path: IndexPath,
        point: CgPoint,
    ) -> Vec<UiDragItem> {
        let _ = (collection_view, session, index_path, point);
        main.never()
    }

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
