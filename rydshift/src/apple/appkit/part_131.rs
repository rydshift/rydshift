// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsComboBox {
    /// `AppKit.NSComboBox.willPopUpNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willPopUpNotification")
    )]
    pub fn will_pop_up_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSComboBox.willDismissNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willDismissNotification")
    )]
    pub fn will_dismiss_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSComboBox.selectionDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selectionDidChangeNotification")
    )]
    pub fn selection_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSComboBox.selectionIsChangingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selectionIsChangingNotification")
    )]
    pub fn selection_is_changing_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSComboBox.init(labelWithString:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(labelWithString:)"))]
    pub fn with_label_with_string(main: MainThread, string_value: &str) -> NsComboBox {
        let _ = string_value;
        main.never()
    }

    /// `AppKit.NSComboBox.init(wrappingLabelWithString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(wrappingLabelWithString:)")
    )]
    pub fn with_wrapping_label_with_string(main: MainThread, string_value: &str) -> NsComboBox {
        let _ = string_value;
        main.never()
    }

    /// `AppKit.NSComboBox.init(labelWithAttributedString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(labelWithAttributedString:)")
    )]
    pub fn with_label_with_attributed_string(
        main: MainThread,
        attributed_string_value: &NsAttributedString,
    ) -> NsComboBox {
        let _ = attributed_string_value;
        main.never()
    }

    /// `AppKit.NSComboBox.init(string:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string(main: MainThread, string_value: &str) -> NsComboBox {
        let _ = string_value;
        main.never()
    }

    /// `AppKit.NSComboBox.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsComboBox {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSComboBox.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsComboBox> {
        let _ = coder;
        main.never()
    }
}

impl NsComboBox {
    /// `AppKit.NSComboBox.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsComboBox {
        main.never()
    }
}

/// `AppKit.NSComboBoxCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSComboBoxCell", main_actor)
)]
pub struct NsComboBoxCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsComboBoxCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsComboBoxCell {
    /// The value as a `AppKit.NSTextFieldCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_text_field_cell(&self) -> NsTextFieldCell {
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

    /// The value, where `object` is a `AppKit.NSComboBoxCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsComboBoxCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsComboBoxCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsComboBoxCell {
    /// `AppKit.NSComboBoxCell.hasVerticalScroller`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasVerticalScroller"))]
    pub fn has_vertical_scroller(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBoxCell.hasVerticalScroller`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasVerticalScroller", set))]
    pub fn set_has_vertical_scroller(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSComboBoxCell.intercellSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intercellSpacing"))]
    pub fn intercell_spacing(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBoxCell.intercellSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intercellSpacing", set))]
    pub fn set_intercell_spacing(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSComboBoxCell.itemHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemHeight"))]
    pub fn item_height(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBoxCell.itemHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemHeight", set))]
    pub fn set_item_height(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSComboBoxCell.numberOfVisibleItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfVisibleItems"))]
    pub fn number_of_visible_items(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBoxCell.numberOfVisibleItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfVisibleItems", set))]
    pub fn set_number_of_visible_items(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSComboBoxCell.isButtonBordered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isButtonBordered"))]
    pub fn is_button_bordered(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSComboBoxCell.isButtonBordered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isButtonBordered", set))]
    pub fn set_is_button_bordered(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
