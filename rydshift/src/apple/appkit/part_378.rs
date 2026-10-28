// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTabViewController {
    /// `AppKit.NSTabViewController.toolbar(_:itemForItemIdentifier:willBeInsertedIntoToolbar:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "toolbar(_:itemForItemIdentifier:willBeInsertedIntoToolbar:)"
        )
    )]
    pub fn toolbar_item_for_item_identifier_will_be_inserted_into_toolbar(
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

    /// `AppKit.NSTabViewController.tabViewDidChangeNumberOfTabViewItems(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tabViewDidChangeNumberOfTabViewItems(_:)")
    )]
    pub fn tab_view_did_change_number_of_tab_view_items(&self, tab_view: &NsTabView) {
        let _ = tab_view;
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.toolbar(_:itemIdentifier:canBeInsertedAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "toolbar(_:itemIdentifier:canBeInsertedAt:)")
    )]
    pub fn toolbar_item_identifier_can_be_inserted_at(
        &self,
        toolbar: &NsToolbar,
        item_identifier: &NsToolbarItemIdentifier,
        index: isize,
    ) -> bool {
        let _ = (toolbar, item_identifier, index);
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.toolbarWillAddItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "toolbarWillAddItem(_:)"))]
    pub fn toolbar_will_add_item(&self, notification: &Notification) {
        let _ = notification;
        match self.absent {}
    }

    /// `AppKit.NSTabViewController.toolbarDidRemoveItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "toolbarDidRemoveItem(_:)"))]
    pub fn toolbar_did_remove_item(&self, notification: &Notification) {
        let _ = notification;
        match self.absent {}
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

impl NsTabViewItem {
    /// `AppKit.NSTabViewItem.init(viewController:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(viewController:)"))]
    pub fn with_view_controller(
        platform: Platform,
        view_controller: &NsViewController,
    ) -> NsTabViewItem {
        let _ = view_controller;
        platform.never()
    }

    /// `AppKit.NSTabViewItem.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(platform: Platform, identifier: Option<&NsObject>) -> NsTabViewItem {
        let _ = identifier;
        platform.never()
    }

    /// `AppKit.NSTabViewItem.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color"))]
    pub fn color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSTabViewItem.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color", set))]
    pub fn set_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTabViewItem.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSTabViewItem.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label", set))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTabViewItem.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTabViewItem.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTabViewItem.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTabViewItem.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view", set))]
    pub fn set_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }
}
