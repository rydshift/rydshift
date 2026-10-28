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
    rydshift_tool::apple(raw = "AppKit.NSTabViewController.TabStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTabViewControllerTabStyle(pub isize);

impl NsTabViewControllerTabStyle {
    /// `AppKit.NSTabViewController.TabStyle.segmentedControlOnTop`.
    pub const SEGMENTED_CONTROL_ON_TOP: NsTabViewControllerTabStyle =
        NsTabViewControllerTabStyle(0);

    /// `AppKit.NSTabViewController.TabStyle.segmentedControlOnBottom`.
    pub const SEGMENTED_CONTROL_ON_BOTTOM: NsTabViewControllerTabStyle =
        NsTabViewControllerTabStyle(1);

    /// `AppKit.NSTabViewController.TabStyle.toolbar`.
    pub const TOOLBAR: NsTabViewControllerTabStyle = NsTabViewControllerTabStyle(2);

    /// `AppKit.NSTabViewController.TabStyle.unspecified`.
    pub const UNSPECIFIED: NsTabViewControllerTabStyle = NsTabViewControllerTabStyle(-1);
}

/// `any AppKit.NSTabViewDelegate`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSTabViewDelegate"))]
pub struct AnyNsTabViewDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTabViewDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTabViewDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTabViewDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsTabViewDelegate {
    /// An object that conforms to `AppKit.NSTabViewDelegate` by `value`'s impl of `NsTabViewDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsTabViewDelegate>(main: MainThread, value: T) -> AnyNsTabViewDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSTabViewDelegate`, which a type conforms to through an adapter: `AnyNsTabViewDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSTabViewDelegate"))]
pub trait NsTabViewDelegate: Sized + 'static {
    optional_requirement!("tabViewDidChangeNumberOfTabViewItems(_:)" fn tab_view_did_change_number_of_tab_view_items(&self, main: MainThread, tab_view: NsTabView));
    optional_requirement!("tabView(_:didSelect:)" fn tab_view_did_select(&self, main: MainThread, tab_view: NsTabView, tab_view_item: Option<NsTabViewItem>));
    optional_requirement!("tabView(_:shouldSelect:)" fn tab_view_should_select(&self, main: MainThread, tab_view: NsTabView, tab_view_item: Option<NsTabViewItem>) -> bool);
    optional_requirement!("tabView(_:willSelect:)" fn tab_view_will_select(&self, main: MainThread, tab_view: NsTabView, tab_view_item: Option<NsTabViewItem>));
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
