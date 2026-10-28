// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionView {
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
}

impl UiCollectionView {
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

impl UiCollectionView {
    /// `UIKit.UICollectionView.presentationIndexPath(forDataSourceIndexPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentationIndexPath(forDataSourceIndexPath:)")
    )]
    pub fn presentation_index_path(
        &self,
        data_source_index_path: Option<&IndexPath>,
    ) -> Option<IndexPath> {
        let _ = data_source_index_path;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.dataSourceIndexPath(forPresentationIndexPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dataSourceIndexPath(forPresentationIndexPath:)")
    )]
    pub fn data_source_index_path(
        &self,
        presentation_index_path: Option<&IndexPath>,
    ) -> Option<IndexPath> {
        let _ = presentation_index_path;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.performUsingPresentationValues(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "performUsingPresentationValues(_:)", callback = "during")
    )]
    pub fn perform_using_presentation_values(&self, actions_to_translate: Box<dyn FnMut()>) {
        let _ = actions_to_translate;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded"))]
    pub fn is_spring_loaded(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionView.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded", set))]
    pub fn set_is_spring_loaded(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
