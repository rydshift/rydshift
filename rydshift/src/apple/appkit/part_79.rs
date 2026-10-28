// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCollectionView {
    /// `AppKit.NSCollectionView.item(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "item(at:)"))]
    pub fn item_at_index_path(&self, index_path: &IndexPath) -> Option<NsCollectionViewItem> {
        let _ = index_path;
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.visibleItems()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "visibleItems()"))]
    pub fn visible_items(&self) -> Vec<NsCollectionViewItem> {
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.indexPath(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexPath(for:)"))]
    pub fn index_path(&self, item: &NsCollectionViewItem) -> Option<IndexPath> {
        let _ = item;
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.indexPathForItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexPathForItem(at:)"))]
    pub fn index_path_for_item(&self, point: CgPoint) -> Option<IndexPath> {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.insertSections(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertSections(_:)"))]
    pub fn insert_sections(&self, sections: &IndexSet) {
        let _ = sections;
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.deleteSections(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deleteSections(_:)"))]
    pub fn delete_sections(&self, sections: &IndexSet) {
        let _ = sections;
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.reloadSections(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reloadSections(_:)"))]
    pub fn reload_sections(&self, sections: &IndexSet) {
        let _ = sections;
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.moveSection(_:toSection:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveSection(_:toSection:)"))]
    pub fn move_section(&self, section: isize, new_section: isize) {
        let _ = (section, new_section);
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.moveItem(at:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveItem(at:to:)"))]
    pub fn move_item(&self, index_path: &IndexPath, new_index_path: &IndexPath) {
        let _ = (index_path, new_index_path);
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.toggleSectionCollapse(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "toggleSectionCollapse(_:)"))]
    pub fn toggle_section_collapse(&self, sender: &NsObject) {
        let _ = sender;
        match self.absent {}
    }
}

impl NsCollectionView {
    /// `AppKit.NSCollectionView.setDraggingSourceOperationMask(_:forLocal:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setDraggingSourceOperationMask(_:forLocal:)")
    )]
    pub fn set_dragging_source_operation_mask(
        &self,
        drag_operation_mask: &NsDragOperation,
        local_destination: bool,
    ) {
        let _ = (drag_operation_mask, local_destination);
        match self.absent {}
    }

    /// `AppKit.NSCollectionView.elementKindInterItemGapIndicator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "elementKindInterItemGapIndicator")
    )]
    pub fn element_kind_inter_item_gap_indicator(main: MainThread) -> String {
        main.never()
    }

    /// `AppKit.NSCollectionView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsCollectionView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSCollectionView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsCollectionView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSCollectionView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsCollectionView {
        main.never()
    }
}

/// `AppKit.NSCollectionViewCompositionalLayout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionViewCompositionalLayout", main_actor)
)]
pub struct NsCollectionViewCompositionalLayout {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionViewCompositionalLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionViewCompositionalLayout {
    /// The value as a `AppKit.NSCollectionViewLayout`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_collection_view_layout(&self) -> NsCollectionViewLayout {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCollectionViewCompositionalLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionViewCompositionalLayout> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionViewCompositionalLayout) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCollectionViewCompositionalLayout {
    /// `AppKit.NSCollectionViewCompositionalLayout.init(section:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(section:)"))]
    pub fn with_section(
        main: MainThread,
        section: &NsCollectionLayoutSection,
    ) -> NsCollectionViewCompositionalLayout {
        let _ = section;
        main.never()
    }

    /// `AppKit.NSCollectionViewCompositionalLayout.init(section:configuration:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(section:configuration:)"))]
    pub fn with_section_configuration(
        main: MainThread,
        section: &NsCollectionLayoutSection,
        configuration: &NsCollectionViewCompositionalLayoutConfiguration,
    ) -> NsCollectionViewCompositionalLayout {
        let _ = (section, configuration);
        main.never()
    }

    /// `AppKit.NSCollectionViewCompositionalLayout.configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "configuration"))]
    pub fn configuration(&self) -> NsCollectionViewCompositionalLayoutConfiguration {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewCompositionalLayout.configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "configuration", set))]
    pub fn set_configuration(&self, value: &NsCollectionViewCompositionalLayoutConfiguration) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewCompositionalLayout.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(
        main: MainThread,
        coder: &NsCoder,
    ) -> Option<NsCollectionViewCompositionalLayout> {
        let _ = coder;
        main.never()
    }
}
