// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSPopUpButtonCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSPopUpButtonCell", main_actor)
)]
pub struct NsPopUpButtonCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsPopUpButtonCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsPopUpButtonCell {
    /// The value as a `AppKit.NSMenuItemCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_menu_item_cell(&self) -> NsMenuItemCell {
        match self.absent {}
    }

    /// The value as a `AppKit.NSButtonCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_button_cell(&self) -> NsButtonCell {
        match self.absent {}
    }

    /// The value as a `AppKit.NSActionCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_action_cell(&self) -> NsActionCell {
        match self.absent {}
    }

    /// The value as a `AppKit.NSCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_cell(&self) -> NsCell {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPopUpButtonCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPopUpButtonCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPopUpButtonCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsPopUpButtonCell {
    /// `AppKit.NSPopUpButtonCell.init(textCell:pullsDown:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:pullsDown:)"))]
    pub fn with_text_cell_pulls_down(
        main: MainThread,
        string_value: &str,
        pull_down: bool,
    ) -> NsPopUpButtonCell {
        let _ = (string_value, pull_down);
        main.never()
    }

    /// `AppKit.NSPopUpButtonCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsPopUpButtonCell {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSPopUpButtonCell.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu"))]
    pub fn menu(&self) -> Option<NsMenu> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopUpButtonCell.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu", set))]
    pub fn set_menu(&self, value: Option<&NsMenu>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.pullsDown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pullsDown"))]
    pub fn pulls_down(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopUpButtonCell.pullsDown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pullsDown", set))]
    pub fn set_pulls_down(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.autoenablesItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autoenablesItems"))]
    pub fn autoenables_items(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopUpButtonCell.autoenablesItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autoenablesItems", set))]
    pub fn set_autoenables_items(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.usesItemFromMenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesItemFromMenu"))]
    pub fn uses_item_from_menu(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopUpButtonCell.usesItemFromMenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesItemFromMenu", set))]
    pub fn set_uses_item_from_menu(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsPopUpButtonCell {
    /// `AppKit.NSPopUpButtonCell.altersStateOfSelectedItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "altersStateOfSelectedItem"))]
    pub fn alters_state_of_selected_item(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopUpButtonCell.altersStateOfSelectedItem`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "altersStateOfSelectedItem", set)
    )]
    pub fn set_alters_state_of_selected_item(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.addItem(withTitle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addItem(withTitle:)"))]
    pub fn add_item(&self, title: &str) {
        let _ = title;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.addItems(withTitles:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addItems(withTitles:)"))]
    pub fn add_items(&self, item_titles: &[&str]) {
        let _ = item_titles;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.insertItem(withTitle:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertItem(withTitle:at:)"))]
    pub fn insert_item(&self, title: &str, index: isize) {
        let _ = (title, index);
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.removeItem(withTitle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeItem(withTitle:)"))]
    pub fn remove_item_with_title(&self, title: &str) {
        let _ = title;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.removeItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeItem(at:)"))]
    pub fn remove_item_at(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.removeAllItems()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAllItems()"))]
    pub fn remove_all_items(&self) {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.itemArray`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemArray"))]
    pub fn item_array(&self) -> Vec<NsMenuItem> {
        match self.absent {}
    }

    /// `AppKit.NSPopUpButtonCell.numberOfItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfItems"))]
    pub fn number_of_items(&self) -> isize {
        match self.absent {}
    }
}
