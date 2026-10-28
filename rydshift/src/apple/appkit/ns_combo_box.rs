// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSComboBox`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSComboBox", main_actor)
)]
pub struct NsComboBox {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsComboBox {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsComboBox {
    /// The value as a `AppKit.NSTextField`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_text_field(&self) -> NsTextField {
        match self.absent {}
    }

    /// The value as a `AppKit.NSControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_control(&self) -> NsControl {
        match self.absent {}
    }

    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSComboBox`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsComboBox> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsComboBox) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsComboBox {
    /// `AppKit.NSComboBox.hasVerticalScroller`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasVerticalScroller"))]
    pub fn has_vertical_scroller(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBox.hasVerticalScroller`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasVerticalScroller", set))]
    pub fn set_has_vertical_scroller(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.intercellSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intercellSpacing"))]
    pub fn intercell_spacing(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBox.intercellSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intercellSpacing", set))]
    pub fn set_intercell_spacing(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.itemHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemHeight"))]
    pub fn item_height(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBox.itemHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemHeight", set))]
    pub fn set_item_height(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.numberOfVisibleItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfVisibleItems"))]
    pub fn number_of_visible_items(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBox.numberOfVisibleItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfVisibleItems", set))]
    pub fn set_number_of_visible_items(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.isButtonBordered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isButtonBordered"))]
    pub fn is_button_bordered(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBox.isButtonBordered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isButtonBordered", set))]
    pub fn set_is_button_bordered(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsComboBox {
    /// `AppKit.NSComboBox.reloadData()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reloadData()"))]
    pub fn reload_data(&self) {
        match self.absent {}
    }

    /// `AppKit.NSComboBox.noteNumberOfItemsChanged()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "noteNumberOfItemsChanged()"))]
    pub fn note_number_of_items_changed(&self) {
        match self.absent {}
    }

    /// `AppKit.NSComboBox.usesDataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesDataSource"))]
    pub fn uses_data_source(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBox.usesDataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesDataSource", set))]
    pub fn set_uses_data_source(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.scrollItemAtIndexToTop(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollItemAtIndexToTop(_:)"))]
    pub fn scroll_item_at_index_to_top(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.scrollItemAtIndexToVisible(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollItemAtIndexToVisible(_:)")
    )]
    pub fn scroll_item_at_index_to_visible(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.selectItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectItem(at:)"))]
    pub fn select_item_at(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.deselectItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deselectItem(at:)"))]
    pub fn deselect_item(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSComboBox.indexOfSelectedItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indexOfSelectedItem"))]
    pub fn index_of_selected_item(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSComboBox.numberOfItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfItems"))]
    pub fn number_of_items(&self) -> isize {
        match self.absent {}
    }
}
