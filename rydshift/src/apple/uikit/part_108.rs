// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCellConfigurationState {
    /// `UIKit.UICellConfigurationState.isPinned`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPinned"))]
    pub fn is_pinned(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICellConfigurationState.isPinned`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPinned", set))]
    pub fn set_is_pinned(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellConfigurationState.isEditing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditing"))]
    pub fn is_editing(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICellConfigurationState.isEditing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditing", set))]
    pub fn set_is_editing(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellConfigurationState.isExpanded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isExpanded"))]
    pub fn is_expanded(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICellConfigurationState.isExpanded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isExpanded", set))]
    pub fn set_is_expanded(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellConfigurationState.isSwiped`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSwiped"))]
    pub fn is_swiped(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICellConfigurationState.isSwiped`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSwiped", set))]
    pub fn set_is_swiped(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellConfigurationState.isReordering`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isReordering"))]
    pub fn is_reordering(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICellConfigurationState.isReordering`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isReordering", set))]
    pub fn set_is_reordering(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UiCellConfigurationState {
    /// `UIKit.UICellConfigurationState.cellDragState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cellDragState"))]
    pub fn cell_drag_state(&self) -> UiCellConfigurationStateDragState {
        match self.absent {}
    }

    /// Sets `UIKit.UICellConfigurationState.cellDragState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cellDragState", set))]
    pub fn set_cell_drag_state(&mut self, value: UiCellConfigurationStateDragState) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellConfigurationState.cellDropState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cellDropState"))]
    pub fn cell_drop_state(&self) -> UiCellConfigurationStateDropState {
        match self.absent {}
    }

    /// Sets `UIKit.UICellConfigurationState.cellDropState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cellDropState", set))]
    pub fn set_cell_drop_state(&mut self, value: UiCellConfigurationStateDropState) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellConfigurationState.init(traitCollection:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(traitCollection:)"))]
    pub fn with_trait_collection(
        platform: Platform,
        trait_collection: &UiTraitCollection,
    ) -> UiCellConfigurationState {
        let _ = trait_collection;
        platform.never()
    }

    /// `UIKit.UICellConfigurationState.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UICellConfigurationState.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UICellConfigurationState.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `UIKit.UICellConfigurationState.DragState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UICellConfigurationState.DragState")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiCellConfigurationStateDragState {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "lifting"))]
    Lifting,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "dragging"))]
    Dragging,
}

/// `UIKit.UICellConfigurationState.DropState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UICellConfigurationState.DropState")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiCellConfigurationStateDropState {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "notTargeted"))]
    NotTargeted,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "targeted"))]
    Targeted,
}

/// `UIKit.UICloudSharingController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICloudSharingController", main_actor)
)]
pub struct UiCloudSharingController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCloudSharingController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCloudSharingController {
    /// The value as a `UIKit.UIViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view_controller(&self) -> UiViewController {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICloudSharingController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCloudSharingController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCloudSharingController) -> bool {
        let _ = other;
        match self.absent {}
    }
}
