// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPopUpButtonCell {
    /// `AppKit.NSPopUpButtonCell.index(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(of:)"))]
    pub fn index_(&self, item: &NsMenuItem) -> isize {
        let _ = item;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.indexOfItem(withTitle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexOfItem(withTitle:)"))]
    pub fn index_of_item_with_title(&self, title: &str) -> isize {
        let _ = title;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.indexOfItem(withTag:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexOfItem(withTag:)"))]
    pub fn index_of_item_with_tag(&self, tag: isize) -> isize {
        let _ = tag;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.indexOfItem(withRepresentedObject:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "indexOfItem(withRepresentedObject:)")
    )]
    pub fn index_of_item_with_represented_object(&self, obj: Option<&NsObject>) -> isize {
        let _ = obj;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.item(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "item(at:)"))]
    pub fn item_at(&self, index: isize) -> Option<NsMenuItem> {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.item(withTitle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "item(withTitle:)"))]
    pub fn item_with_title(&self, title: &str) -> Option<NsMenuItem> {
        let _ = title;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.lastItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lastItem"))]
    pub fn last_item(&self) -> Option<NsMenuItem> {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.select(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "select(_:)"))]
    pub fn select(&self, item: Option<&NsMenuItem>) {
        let _ = item;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.selectItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectItem(at:)"))]
    pub fn select_item_at(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.selectItem(withTitle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectItem(withTitle:)"))]
    pub fn select_item_with_title(&self, title: &str) {
        let _ = title;
        match self.absent {}
    }
}

impl NsPopUpButtonCell {
    /// `AppKit.NSPopUpButtonCell.selectItem(withTag:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectItem(withTag:)"))]
    pub fn select_item_with_tag(&self, tag: isize) -> bool {
        let _ = tag;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.setTitle(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setTitle(_:)"))]
    pub fn set_title(&self, string: Option<&str>) {
        let _ = string;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.selectedItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedItem"))]
    pub fn selected_item(&self) -> Option<NsMenuItem> {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.indexOfSelectedItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indexOfSelectedItem"))]
    pub fn index_of_selected_item(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.synchronizeTitleAndSelectedItem()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "synchronizeTitleAndSelectedItem()")
    )]
    pub fn synchronize_title_and_selected_item(&self) {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.itemTitle(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "itemTitle(at:)"))]
    pub fn item_title(&self, index: isize) -> String {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.itemTitles`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemTitles"))]
    pub fn item_titles(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.titleOfSelectedItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titleOfSelectedItem"))]
    pub fn title_of_selected_item(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.attachPopUp(withFrame:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "attachPopUp(withFrame:in:)"))]
    pub fn attach_pop_up(&self, cell_frame: CgRect, control_view: &NsView) {
        let _ = (cell_frame, control_view);
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.dismissPopUp()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dismissPopUp()"))]
    pub fn dismiss_pop_up(&self) {
        match self.absent {}
    }
}

impl NsPopUpButtonCell {
    /// `AppKit.NSPopUpButtonCell.performClick(withFrame:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "performClick(withFrame:in:)"))]
    pub fn perform_click(&self, frame: CgRect, control_view: &NsView) {
        let _ = (frame, control_view);
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.arrowPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "arrowPosition"))]
    pub fn arrow_position(&self) -> NsPopUpButtonArrowPosition {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopUpButtonCell.arrowPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "arrowPosition", set))]
    pub fn set_arrow_position(&self, value: NsPopUpButtonArrowPosition) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.willPopUpNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willPopUpNotification")
    )]
    pub fn will_pop_up_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSPopUpButtonCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsPopUpButtonCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSPopUpButtonCell.init(imageCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(imageCell:)"))]
    pub fn with_image_cell(main: MainThread, image: Option<&NsImage>) -> NsPopUpButtonCell {
        let _ = image;
        main.never()
    }

    /// `AppKit.NSPopUpButtonCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsPopUpButtonCell {
        main.never()
    }

    /// `AppKit.NSPopUpButtonCell.validateMenuItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "validateMenuItem(_:)"))]
    pub fn validate_menu_item(&self, menu_item: &NsMenuItem) -> bool {
        let _ = menu_item;
        match self.absent {}
    }
}
