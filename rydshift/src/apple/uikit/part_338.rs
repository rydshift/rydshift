// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextDragPreviewRenderer {
    /// `UIKit.UITextDragPreviewRenderer.init(layoutManager:range:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(layoutManager:range:)"))]
    pub fn with_layout_manager_range(
        main: MainThread,
        layout_manager: &NsLayoutManager,
        range: NsRange,
    ) -> UiTextDragPreviewRenderer {
        let _ = (layout_manager, range);
        main.never()
    }

    /// `UIKit.UITextDragPreviewRenderer.init(layoutManager:range:unifyRects:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(layoutManager:range:unifyRects:)")
    )]
    pub fn with_layout_manager_range_unify_rects(
        main: MainThread,
        layout_manager: &NsLayoutManager,
        range: NsRange,
        unify_rects: bool,
    ) -> UiTextDragPreviewRenderer {
        let _ = (layout_manager, range, unify_rects);
        main.never()
    }

    /// `UIKit.UITextDragPreviewRenderer.layoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutManager"))]
    pub fn layout_manager(&self) -> NsLayoutManager {
        match self.absent {}
    }

    /// `UIKit.UITextDragPreviewRenderer.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> UiImage {
        match self.absent {}
    }

    /// `UIKit.UITextDragPreviewRenderer.firstLineRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "firstLineRect"))]
    pub fn first_line_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.UITextDragPreviewRenderer.bodyRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bodyRect"))]
    pub fn body_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.UITextDragPreviewRenderer.lastLineRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lastLineRect"))]
    pub fn last_line_rect(&self) -> CgRect {
        match self.absent {}
    }
}

/// `UIKit.UITextDropEditability`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UITextDropEditability"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTextDropEditability {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "no"))]
    No,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "temporary"))]
    Temporary,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "yes"))]
    Yes,
}

/// `UIKit.UITextDropProposal`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITextDropProposal", main_actor)
)]
pub struct UiTextDropProposal {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextDropProposal {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextDropProposal {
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

    /// The value, where `object` is a `UIKit.UITextDropProposal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextDropProposal> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextDropProposal) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTextDropProposal {
    /// `UIKit.UITextDropProposal.dropAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dropAction"))]
    pub fn drop_action(&self) -> UiTextDropProposalAction {
        match self.absent {}
    }

    /// Sets `UIKit.UITextDropProposal.dropAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dropAction", set))]
    pub fn set_drop_action(&self, value: UiTextDropProposalAction) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextDropProposal.dropProgressMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dropProgressMode"))]
    pub fn drop_progress_mode(&self) -> UiTextDropProposalProgressMode {
        match self.absent {}
    }

    /// Sets `UIKit.UITextDropProposal.dropProgressMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dropProgressMode", set))]
    pub fn set_drop_progress_mode(&self, value: UiTextDropProposalProgressMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextDropProposal.useFastSameViewOperations`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "useFastSameViewOperations"))]
    pub fn use_fast_same_view_operations(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITextDropProposal.useFastSameViewOperations`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "useFastSameViewOperations", set)
    )]
    pub fn set_use_fast_same_view_operations(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextDropProposal.dropPerformer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dropPerformer"))]
    pub fn drop_performer(&self) -> UiTextDropProposalPerformer {
        match self.absent {}
    }

    /// Sets `UIKit.UITextDropProposal.dropPerformer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dropPerformer", set))]
    pub fn set_drop_performer(&self, value: UiTextDropProposalPerformer) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextDropProposal.init(operation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(operation:)"))]
    pub fn with_operation(main: MainThread, operation: UiDropOperation) -> UiTextDropProposal {
        let _ = operation;
        main.never()
    }
}

/// `UIKit.UITextDropProposal.Action`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITextDropProposal.Action")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTextDropProposalAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "insert"))]
    Insert,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "replaceSelection"))]
    ReplaceSelection,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "replaceAll"))]
    ReplaceAll,
}

/// `UIKit.UITextDropProposal.Performer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITextDropProposal.Performer")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTextDropProposalPerformer {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "view"))]
    View,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "delegate"))]
    Delegate,
}

/// `UIKit.UITextDropProposal.ProgressMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITextDropProposal.ProgressMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTextDropProposalProgressMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "system"))]
    System,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "custom"))]
    Custom,
}
