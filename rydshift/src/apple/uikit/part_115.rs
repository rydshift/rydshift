// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionView {
    /// `UIKit.UICollectionView.deleteItems(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deleteItems(at:)"))]
    pub fn delete_items(&self, index_paths: &[&IndexPath]) {
        let _ = index_paths;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.moveItem(at:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveItem(at:to:)"))]
    pub fn move_item(&self, index_path: &IndexPath, new_index_path: &IndexPath) {
        let _ = (index_path, new_index_path);
        match self.absent {}
    }

    /// `UIKit.UICollectionView.reloadItems(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reloadItems(at:)"))]
    pub fn reload_items(&self, index_paths: &[&IndexPath]) {
        let _ = index_paths;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.reconfigureItems(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reconfigureItems(at:)"))]
    pub fn reconfigure_items(&self, index_paths: &[&IndexPath]) {
        let _ = index_paths;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.beginInteractiveMovementForItem(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "beginInteractiveMovementForItem(at:)")
    )]
    pub fn begin_interactive_movement_for_item(&self, index_path: &IndexPath) -> bool {
        let _ = index_path;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.updateInteractiveMovementTargetPosition(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "updateInteractiveMovementTargetPosition(_:)")
    )]
    pub fn update_interactive_movement_target_position(&self, target_position: CgPoint) {
        let _ = target_position;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.endInteractiveMovement()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endInteractiveMovement()"))]
    pub fn end_interactive_movement(&self) {
        match self.absent {}
    }

    /// `UIKit.UICollectionView.cancelInteractiveMovement()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cancelInteractiveMovement()"))]
    pub fn cancel_interactive_movement(&self) {
        match self.absent {}
    }

    /// `UIKit.UICollectionView.remembersLastFocusedIndexPath`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "remembersLastFocusedIndexPath")
    )]
    pub fn remembers_last_focused_index_path(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionView.remembersLastFocusedIndexPath`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "remembersLastFocusedIndexPath", set)
    )]
    pub fn set_remembers_last_focused_index_path(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UiCollectionView {
    /// `UIKit.UICollectionView.selectionFollowsFocus`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionFollowsFocus"))]
    pub fn selection_follows_focus(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionView.selectionFollowsFocus`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selectionFollowsFocus", set)
    )]
    pub fn set_selection_follows_focus(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.allowsFocus`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsFocus"))]
    pub fn allows_focus(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionView.allowsFocus`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsFocus", set))]
    pub fn set_allows_focus(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.allowsFocusDuringEditing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsFocusDuringEditing"))]
    pub fn allows_focus_during_editing(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionView.allowsFocusDuringEditing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsFocusDuringEditing", set)
    )]
    pub fn set_allows_focus_during_editing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.hasActiveDrag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasActiveDrag"))]
    pub fn has_active_drag(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UICollectionView.hasActiveDrop`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasActiveDrop"))]
    pub fn has_active_drop(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UICollectionView.isEditing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditing"))]
    pub fn is_editing(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionView.isEditing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditing", set))]
    pub fn set_is_editing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UiCollectionView {
    /// `UIKit.UICollectionView.allowsSelectionDuringEditing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsSelectionDuringEditing")
    )]
    pub fn allows_selection_during_editing(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionView.allowsSelectionDuringEditing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsSelectionDuringEditing", set)
    )]
    pub fn set_allows_selection_during_editing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.allowsMultipleSelectionDuringEditing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsMultipleSelectionDuringEditing")
    )]
    pub fn allows_multiple_selection_during_editing(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionView.allowsMultipleSelectionDuringEditing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsMultipleSelectionDuringEditing", set)
    )]
    pub fn set_allows_multiple_selection_during_editing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.elementKindSectionHeader`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "elementKindSectionHeader")
    )]
    pub fn element_kind_section_header(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UICollectionView.elementKindSectionFooter`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "elementKindSectionFooter")
    )]
    pub fn element_kind_section_footer(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UICollectionView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiCollectionView {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UICollectionView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCollectionView {
        main.never()
    }

    /// `UIKit.UICollectionView.presentationSectionIndex(forDataSourceSectionIndex:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentationSectionIndex(forDataSourceSectionIndex:)")
    )]
    pub fn presentation_section_index(&self, data_source_section_index: isize) -> isize {
        let _ = data_source_section_index;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.dataSourceSectionIndex(forPresentationSectionIndex:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dataSourceSectionIndex(forPresentationSectionIndex:)")
    )]
    pub fn data_source_section_index(&self, presentation_section_index: isize) -> isize {
        let _ = presentation_section_index;
        match self.absent {}
    }
}
