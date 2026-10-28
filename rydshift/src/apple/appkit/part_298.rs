// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTabView {
    /// `AppKit.NSTabView.selectTabViewItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectTabViewItem(_:)"))]
    pub fn select_tab_view_item(&self, tab_view_item: Option<&NsTabViewItem>) {
        let _ = tab_view_item;
        match self.absent {}
    }

    /// `AppKit.NSTabView.selectTabViewItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectTabViewItem(at:)"))]
    pub fn select_tab_view_item_at(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSTabView.selectTabViewItem(withIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "selectTabViewItem(withIdentifier:)")
    )]
    pub fn select_tab_view_item_with_identifier(&self, identifier: &NsObject) {
        let _ = identifier;
        match self.absent {}
    }

    /// `AppKit.NSTabView.takeSelectedTabViewItemFromSender(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "takeSelectedTabViewItemFromSender(_:)")
    )]
    pub fn take_selected_tab_view_item_from_sender(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTabView.selectFirstTabViewItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectFirstTabViewItem(_:)"))]
    pub fn select_first_tab_view_item(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTabView.selectLastTabViewItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectLastTabViewItem(_:)"))]
    pub fn select_last_tab_view_item(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTabView.selectNextTabViewItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectNextTabViewItem(_:)"))]
    pub fn select_next_tab_view_item(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTabView.selectPreviousTabViewItem(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "selectPreviousTabViewItem(_:)")
    )]
    pub fn select_previous_tab_view_item(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTabView.selectedTabViewItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedTabViewItem"))]
    pub fn selected_tab_view_item(&self) -> Option<NsTabViewItem> {
        match self.absent {}
    }

    /// `AppKit.NSTabView.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font"))]
    pub fn font(&self) -> NsFont {
        match self.absent {}
    }
}

impl NsTabView {
    /// Sets `AppKit.NSTabView.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font", set))]
    pub fn set_font(&self, value: &NsFont) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTabView.tabViewType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabViewType"))]
    pub fn tab_view_type(&self) -> NsTabViewTabType {
        match self.absent {}
    }

    /// Sets `AppKit.NSTabView.tabViewType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabViewType", set))]
    pub fn set_tab_view_type(&self, value: NsTabViewTabType) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTabView.tabPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabPosition"))]
    pub fn tab_position(&self) -> NsTabViewTabPosition {
        match self.absent {}
    }

    /// Sets `AppKit.NSTabView.tabPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabPosition", set))]
    pub fn set_tab_position(&self, value: NsTabViewTabPosition) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTabView.tabViewBorderType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabViewBorderType"))]
    pub fn tab_view_border_type(&self) -> NsTabViewTabViewBorderType {
        match self.absent {}
    }

    /// Sets `AppKit.NSTabView.tabViewBorderType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabViewBorderType", set))]
    pub fn set_tab_view_border_type(&self, value: NsTabViewTabViewBorderType) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTabView.tabViewItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabViewItems"))]
    pub fn tab_view_items(&self) -> Vec<NsTabViewItem> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTabView.tabViewItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabViewItems", set))]
    pub fn set_tab_view_items(&self, value: &[&NsTabViewItem]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTabView.allowsTruncatedLabels`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsTruncatedLabels"))]
    pub fn allows_truncated_labels(&self) -> bool {
        match self.absent {}
    }
}

impl NsTabView {
    /// Sets `AppKit.NSTabView.allowsTruncatedLabels`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsTruncatedLabels", set)
    )]
    pub fn set_allows_truncated_labels(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTabView.minimumSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumSize"))]
    pub fn minimum_size(&self) -> CgSize {
        match self.absent {}
    }

    /// `AppKit.NSTabView.drawsBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsBackground"))]
    pub fn draws_background(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTabView.drawsBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsBackground", set))]
    pub fn set_draws_background(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTabView.addTabViewItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addTabViewItem(_:)"))]
    pub fn add_tab_view_item(&self, tab_view_item: &NsTabViewItem) {
        let _ = tab_view_item;
        match self.absent {}
    }

    /// `AppKit.NSTabView.insertTabViewItem(_:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertTabViewItem(_:at:)"))]
    pub fn insert_tab_view_item(&self, tab_view_item: &NsTabViewItem, index: isize) {
        let _ = (tab_view_item, index);
        match self.absent {}
    }

    /// `AppKit.NSTabView.removeTabViewItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeTabViewItem(_:)"))]
    pub fn remove_tab_view_item(&self, tab_view_item: &NsTabViewItem) {
        let _ = tab_view_item;
        match self.absent {}
    }

    /// `AppKit.NSTabView.tabViewItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tabViewItem(at:)"))]
    pub fn tab_view_item_at_cg_point(&self, point: CgPoint) -> Option<NsTabViewItem> {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSTabView.contentRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentRect"))]
    pub fn content_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSTabView.numberOfTabViewItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfTabViewItems"))]
    pub fn number_of_tab_view_items(&self) -> isize {
        match self.absent {}
    }
}
