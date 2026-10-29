// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSwitch {
    /// `AppKit.NSSwitch.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state"))]
    pub fn state(&self) -> NsControlStateValue {
        match self.absent {}
    }

    /// Sets `AppKit.NSSwitch.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state", set))]
    pub fn set_state(&self, value: &NsControlStateValue) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSwitch.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsSwitch {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSSwitch.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsSwitch> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSSwitch.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsSwitch {
        main.never()
    }

    /// `AppKit.NSSwitch.accessibilityLabel()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityLabel()"))]
    pub fn accessibility_label(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSSwitch.accessibilityPerformPress()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityPerformPress()"))]
    pub fn accessibility_perform_press(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSSwitch.accessibilityValue()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityValue()"))]
    pub fn accessibility_value(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSSwitch.accessibilityPerformIncrement()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformIncrement()")
    )]
    pub fn accessibility_perform_increment(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSSwitch.accessibilityPerformDecrement()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformDecrement()")
    )]
    pub fn accessibility_perform_decrement(&self) -> bool {
        match self.absent {}
    }
}

/// `AppKit.NSTabView`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTabView", main_actor))]
pub struct NsTabView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTabView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTabView {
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

    /// The value, where `object` is a `AppKit.NSTabView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTabView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTabView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
