// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTabViewController {
    /// `AppKit.NSTabViewController.selectedTabViewItemIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedTabViewItemIndex"))]
    pub fn selected_tab_view_item_index(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSTabViewController.selectedTabViewItemIndex`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selectedTabViewItemIndex", set)
    )]
    pub fn set_selected_tab_view_item_index(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.addTabViewItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addTabViewItem(_:)"))]
    pub fn add_tab_view_item(&self, tab_view_item: &NsTabViewItem) {
        let _ = tab_view_item;
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.insertTabViewItem(_:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertTabViewItem(_:at:)"))]
    pub fn insert_tab_view_item(&self, tab_view_item: &NsTabViewItem, index: isize) {
        let _ = (tab_view_item, index);
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.removeTabViewItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeTabViewItem(_:)"))]
    pub fn remove_tab_view_item(&self, tab_view_item: &NsTabViewItem) {
        let _ = tab_view_item;
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.tabViewItem(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tabViewItem(for:)"))]
    pub fn tab_view_item(&self, view_controller: &NsViewController) -> Option<NsTabViewItem> {
        let _ = view_controller;
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.viewDidLoad()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewDidLoad()"))]
    pub fn view_did_load(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.tabView(_:willSelect:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tabView(_:willSelect:)"))]
    pub fn tab_view_will_select(
        &self,
        tab_view: &NsTabView,
        tab_view_item: Option<&NsTabViewItem>,
    ) {
        let _ = (tab_view, tab_view_item);
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.tabView(_:didSelect:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tabView(_:didSelect:)"))]
    pub fn tab_view_did_select(&self, tab_view: &NsTabView, tab_view_item: Option<&NsTabViewItem>) {
        let _ = (tab_view, tab_view_item);
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.tabView(_:shouldSelect:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tabView(_:shouldSelect:)"))]
    pub fn tab_view_should_select(
        &self,
        tab_view: &NsTabView,
        tab_view_item: Option<&NsTabViewItem>,
    ) -> bool {
        let _ = (tab_view, tab_view_item);
        match self.absent {}
    }
}

impl NsTabViewController {
    /// `AppKit.NSTabViewController.toolbar(_:itemForItemIdentifier:willBeInsertedIntoToolbar:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "toolbar(_:itemForItemIdentifier:willBeInsertedIntoToolbar:)"
        )
    )]
    pub fn toolbar(
        &self,
        toolbar: &NsToolbar,
        item_identifier: &NsToolbarItemIdentifier,
        flag: bool,
    ) -> Option<NsToolbarItem> {
        let _ = (toolbar, item_identifier, flag);
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.toolbarDefaultItemIdentifiers(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "toolbarDefaultItemIdentifiers(_:)")
    )]
    pub fn toolbar_default_item_identifiers(
        &self,
        toolbar: &NsToolbar,
    ) -> Vec<NsToolbarItemIdentifier> {
        let _ = toolbar;
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.toolbarAllowedItemIdentifiers(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "toolbarAllowedItemIdentifiers(_:)")
    )]
    pub fn toolbar_allowed_item_identifiers(
        &self,
        toolbar: &NsToolbar,
    ) -> Vec<NsToolbarItemIdentifier> {
        let _ = toolbar;
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.toolbarSelectableItemIdentifiers(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "toolbarSelectableItemIdentifiers(_:)")
    )]
    pub fn toolbar_selectable_item_identifiers(
        &self,
        toolbar: &NsToolbar,
    ) -> Vec<NsToolbarItemIdentifier> {
        let _ = toolbar;
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsTabViewController> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSTabViewController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsTabViewController {
        main.never()
    }
}

/// `AppKit.NSTabViewController.TabStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSTabViewController.TabStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTabViewControllerTabStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "segmentedControlOnTop"))]
    SegmentedControlOnTop,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "segmentedControlOnBottom"))]
    SegmentedControlOnBottom,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "toolbar"))]
    Toolbar,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unspecified"))]
    Unspecified,
}

/// `AppKit.NSTabViewItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTabViewItem"))]
pub struct NsTabViewItem {
    pub(crate) absent: Absent,
}

impl Clone for NsTabViewItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTabViewItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTabViewItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTabViewItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTabViewItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}
