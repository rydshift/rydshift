// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPopUpButton {
    /// `AppKit.NSPopUpButton.numberOfItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfItems"))]
    pub fn number_of_items(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.index(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(of:)"))]
    pub fn index_(&self, item: &NsMenuItem) -> isize {
        let _ = item;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.indexOfItem(withTitle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexOfItem(withTitle:)"))]
    pub fn index_of_item_with_title(&self, title: &str) -> isize {
        let _ = title;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.indexOfItem(withTag:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexOfItem(withTag:)"))]
    pub fn index_of_item_with_tag(&self, tag: isize) -> isize {
        let _ = tag;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.indexOfItem(withRepresentedObject:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "indexOfItem(withRepresentedObject:)")
    )]
    pub fn index_of_item_with_represented_object(&self, obj: Option<&NsObject>) -> isize {
        let _ = obj;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.item(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "item(at:)"))]
    pub fn item_at(&self, index: isize) -> Option<NsMenuItem> {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.item(withTitle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "item(withTitle:)"))]
    pub fn item_with_title(&self, title: &str) -> Option<NsMenuItem> {
        let _ = title;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.lastItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lastItem"))]
    pub fn last_item(&self) -> Option<NsMenuItem> {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.select(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "select(_:)"))]
    pub fn select(&self, item: Option<&NsMenuItem>) {
        let _ = item;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.selectItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectItem(at:)"))]
    pub fn select_item_at(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }
}

impl NsPopUpButton {
    /// `AppKit.NSPopUpButton.selectItem(withTitle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectItem(withTitle:)"))]
    pub fn select_item_with_title(&self, title: &str) {
        let _ = title;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.selectItem(withTag:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectItem(withTag:)"))]
    pub fn select_item_with_tag(&self, tag: isize) -> bool {
        let _ = tag;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.setTitle(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setTitle(_:)"))]
    pub fn set_title(&self, string: &str) {
        let _ = string;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.selectedItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedItem"))]
    pub fn selected_item(&self) -> Option<NsMenuItem> {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.indexOfSelectedItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indexOfSelectedItem"))]
    pub fn index_of_selected_item(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.synchronizeTitleAndSelectedItem()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "synchronizeTitleAndSelectedItem()")
    )]
    pub fn synchronize_title_and_selected_item(&self) {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.itemTitle(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "itemTitle(at:)"))]
    pub fn item_title(&self, index: isize) -> String {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.itemTitles`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemTitles"))]
    pub fn item_titles(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.titleOfSelectedItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titleOfSelectedItem"))]
    pub fn title_of_selected_item(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.selectedTag()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectedTag()"))]
    pub fn selected_tag(&self) -> isize {
        match self.absent {}
    }
}

impl NsPopUpButton {
    /// `AppKit.NSPopUpButton.willPopUpNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willPopUpNotification")
    )]
    pub fn will_pop_up_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSPopUpButton.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsPopUpButton {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSPopUpButton.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsPopUpButton> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSPopUpButton.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsPopUpButton {
        main.never()
    }
}

/// `AppKit.NSPopUpButton.ArrowPosition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSPopUpButton.ArrowPosition")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsPopUpButtonArrowPosition(pub usize);

impl NsPopUpButtonArrowPosition {
    /// `AppKit.NSPopUpButton.ArrowPosition.noArrow`.
    pub const NO_ARROW: NsPopUpButtonArrowPosition = NsPopUpButtonArrowPosition(0);

    /// `AppKit.NSPopUpButton.ArrowPosition.arrowAtCenter`.
    pub const ARROW_AT_CENTER: NsPopUpButtonArrowPosition = NsPopUpButtonArrowPosition(1);

    /// `AppKit.NSPopUpButton.ArrowPosition.arrowAtBottom`.
    pub const ARROW_AT_BOTTOM: NsPopUpButtonArrowPosition = NsPopUpButtonArrowPosition(2);
}
