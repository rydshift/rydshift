// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UICollectionViewDropDelegate`, which a type conforms to through an adapter: `AnyUiCollectionViewDropDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UICollectionViewDropDelegate")
)]
pub trait UiCollectionViewDropDelegate: Sized + 'static {
    /// `UIKit.UICollectionViewDropDelegate.collectionView(_:canHandle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:canHandle:)")
    )]
    fn collection_view_can_handle(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        session: AnyUiDropSession,
    ) -> bool {
        let _ = (collection_view, session);
        main.never()
    }

    /// `UIKit.UICollectionViewDropDelegate.collectionView(_:dropPreviewParametersForItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:dropPreviewParametersForItemAt:)")
    )]
    fn collection_view_drop_preview_parameters_for_item_at(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        index_path: IndexPath,
    ) -> Option<UiDragPreviewParameters> {
        let _ = (collection_view, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewDropDelegate.collectionView(_:dropSessionDidEnd:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:dropSessionDidEnd:)")
    )]
    fn collection_view_drop_session_did_end(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        session: AnyUiDropSession,
    ) {
        let _ = (collection_view, session);
        main.never()
    }

    /// `UIKit.UICollectionViewDropDelegate.collectionView(_:dropSessionDidEnter:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:dropSessionDidEnter:)")
    )]
    fn collection_view_drop_session_did_enter(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        session: AnyUiDropSession,
    ) {
        let _ = (collection_view, session);
        main.never()
    }

    /// `UIKit.UICollectionViewDropDelegate.collectionView(_:dropSessionDidExit:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:dropSessionDidExit:)")
    )]
    fn collection_view_drop_session_did_exit(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        session: AnyUiDropSession,
    ) {
        let _ = (collection_view, session);
        main.never()
    }

    /// `UIKit.UICollectionViewDropDelegate.collectionView(_:dropSessionDidUpdate:withDestinationIndexPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "collectionView(_:dropSessionDidUpdate:withDestinationIndexPath:)"
        )
    )]
    fn collection_view_drop_session_did_update_with_destination_index_path(
        &self,
        main: MainThread,
        collection_view: UiCollectionView,
        session: AnyUiDropSession,
        destination_index_path: Option<IndexPath>,
    ) -> UiCollectionViewDropProposal {
        let _ = (collection_view, session, destination_index_path);
        main.never()
    }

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
