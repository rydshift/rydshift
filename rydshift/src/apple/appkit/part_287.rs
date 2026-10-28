// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSplitViewController {
    /// `AppKit.NSSplitViewController.splitView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "splitView"))]
    pub fn split_view(&self) -> NsSplitView {
        match self.absent {}
    }

    /// Sets `AppKit.NSSplitViewController.splitView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "splitView", set))]
    pub fn set_split_view(&self, value: &NsSplitView) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSplitViewController.splitViewItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "splitViewItems"))]
    pub fn split_view_items(&self) -> Vec<NsSplitViewItem> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSplitViewController.splitViewItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "splitViewItems", set))]
    pub fn set_split_view_items(&self, value: &[&NsSplitViewItem]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSplitViewController.addSplitViewItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addSplitViewItem(_:)"))]
    pub fn add_split_view_item(&self, split_view_item: &NsSplitViewItem) {
        let _ = split_view_item;
        match self.absent {}
    }

    /// `AppKit.NSSplitViewController.insertSplitViewItem(_:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertSplitViewItem(_:at:)"))]
    pub fn insert_split_view_item(&self, split_view_item: &NsSplitViewItem, index: isize) {
        let _ = (split_view_item, index);
        match self.absent {}
    }

    /// `AppKit.NSSplitViewController.removeSplitViewItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeSplitViewItem(_:)"))]
    pub fn remove_split_view_item(&self, split_view_item: &NsSplitViewItem) {
        let _ = split_view_item;
        match self.absent {}
    }

    /// `AppKit.NSSplitViewController.splitViewItem(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "splitViewItem(for:)"))]
    pub fn split_view_item(&self, view_controller: &NsViewController) -> Option<NsSplitViewItem> {
        let _ = view_controller;
        match self.absent {}
    }

    /// `AppKit.NSSplitViewController.minimumThicknessForInlineSidebars`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minimumThicknessForInlineSidebars")
    )]
    pub fn minimum_thickness_for_inline_sidebars(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSSplitViewController.minimumThicknessForInlineSidebars`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minimumThicknessForInlineSidebars", set)
    )]
    pub fn set_minimum_thickness_for_inline_sidebars(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl NsSplitViewController {
    /// `AppKit.NSSplitViewController.viewDidLoad()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewDidLoad()"))]
    pub fn view_did_load(&self) {
        match self.absent {}
    }

    /// `AppKit.NSSplitViewController.splitView(_:canCollapseSubview:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "splitView(_:canCollapseSubview:)")
    )]
    pub fn split_view_can_collapse_subview(
        &self,
        split_view: &NsSplitView,
        subview: &NsView,
    ) -> bool {
        let _ = (split_view, subview);
        match self.absent {}
    }

    /// `AppKit.NSSplitViewController.splitView(_:shouldHideDividerAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "splitView(_:shouldHideDividerAt:)")
    )]
    pub fn split_view_should_hide_divider_at(
        &self,
        split_view: &NsSplitView,
        divider_index: isize,
    ) -> bool {
        let _ = (split_view, divider_index);
        match self.absent {}
    }

    /// `AppKit.NSSplitViewController.splitView(_:effectiveRect:forDrawnRect:ofDividerAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "splitView(_:effectiveRect:forDrawnRect:ofDividerAt:)")
    )]
    pub fn split_view_effective_rect_for_drawn_rect_of_divider_at(
        &self,
        split_view: &NsSplitView,
        proposed_effective_rect: CgRect,
        drawn_rect: CgRect,
        divider_index: isize,
    ) -> CgRect {
        let _ = (
            split_view,
            proposed_effective_rect,
            drawn_rect,
            divider_index,
        );
        match self.absent {}
    }

    /// `AppKit.NSSplitViewController.splitView(_:additionalEffectiveRectOfDividerAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "splitView(_:additionalEffectiveRectOfDividerAt:)")
    )]
    pub fn split_view_additional_effective_rect_of_divider_at(
        &self,
        split_view: &NsSplitView,
        divider_index: isize,
    ) -> CgRect {
        let _ = (split_view, divider_index);
        match self.absent {}
    }

    /// `AppKit.NSSplitViewController.toggleSidebar(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "toggleSidebar(_:)"))]
    pub fn toggle_sidebar(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSSplitViewController.toggleInspector(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "toggleInspector(_:)"))]
    pub fn toggle_inspector(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSSplitViewController.automaticDimension`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automaticDimension"))]
    pub fn automatic_dimension(main: MainThread) -> f64 {
        main.never()
    }

    /// `AppKit.NSSplitViewController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsSplitViewController> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSSplitViewController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsSplitViewController {
        main.never()
    }
}

/// `AppKit.NSSplitView.DividerStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSSplitView.DividerStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsSplitViewDividerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "thick"))]
    Thick,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "thin"))]
    Thin,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "paneSplitter"))]
    PaneSplitter,
}

/// `AppKit.NSSplitViewItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSSplitViewItem"))]
pub struct NsSplitViewItem {
    pub(crate) absent: Absent,
}

impl Clone for NsSplitViewItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsSplitViewItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSSplitViewItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSplitViewItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSplitViewItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}
