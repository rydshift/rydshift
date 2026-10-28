// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPopoverCloseReason {
    /// `AppKit.NSPopover.CloseReason.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: &str) -> NsPopoverCloseReason {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSPopover.CloseReason.standard`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "standard", main_actor)
    )]
    pub fn standard(main: MainThread) -> NsPopoverCloseReason {
        main.never()
    }

    /// `AppKit.NSPopover.CloseReason.detachToWindow`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "detachToWindow", main_actor)
    )]
    pub fn detach_to_window(main: MainThread) -> NsPopoverCloseReason {
        main.never()
    }
}

/// `AppKit.NSPopoverTouchBarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSPopoverTouchBarItem", main_actor)
)]
pub struct NsPopoverTouchBarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsPopoverTouchBarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsPopoverTouchBarItem {
    /// The value as a `AppKit.NSTouchBarItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_touch_bar_item(&self) -> NsTouchBarItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPopoverTouchBarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPopoverTouchBarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPopoverTouchBarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsPopoverTouchBarItem {
    /// `AppKit.NSPopoverTouchBarItem.popoverTouchBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "popoverTouchBar"))]
    pub fn popover_touch_bar(&self) -> NsTouchBar {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopoverTouchBarItem.popoverTouchBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "popoverTouchBar", set))]
    pub fn set_popover_touch_bar(&self, value: &NsTouchBar) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopoverTouchBarItem.customizationLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customizationLabel"))]
    pub fn customization_label(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopoverTouchBarItem.customizationLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customizationLabel", set))]
    pub fn set_customization_label(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopoverTouchBarItem.collapsedRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collapsedRepresentation"))]
    pub fn collapsed_representation(&self) -> NsView {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopoverTouchBarItem.collapsedRepresentation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "collapsedRepresentation", set)
    )]
    pub fn set_collapsed_representation(&self, value: &NsView) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopoverTouchBarItem.collapsedRepresentationImage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "collapsedRepresentationImage")
    )]
    pub fn collapsed_representation_image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopoverTouchBarItem.collapsedRepresentationImage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "collapsedRepresentationImage", set)
    )]
    pub fn set_collapsed_representation_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopoverTouchBarItem.collapsedRepresentationLabel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "collapsedRepresentationLabel")
    )]
    pub fn collapsed_representation_label(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopoverTouchBarItem.collapsedRepresentationLabel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "collapsedRepresentationLabel", set)
    )]
    pub fn set_collapsed_representation_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

impl NsPopoverTouchBarItem {
    /// `AppKit.NSPopoverTouchBarItem.pressAndHoldTouchBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pressAndHoldTouchBar"))]
    pub fn press_and_hold_touch_bar(&self) -> Option<NsTouchBar> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopoverTouchBarItem.pressAndHoldTouchBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pressAndHoldTouchBar", set))]
    pub fn set_press_and_hold_touch_bar(&self, value: Option<&NsTouchBar>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopoverTouchBarItem.showsCloseButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsCloseButton"))]
    pub fn shows_close_button(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopoverTouchBarItem.showsCloseButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsCloseButton", set))]
    pub fn set_shows_close_button(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopoverTouchBarItem.showPopover(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "showPopover(_:)"))]
    pub fn show_popover(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSPopoverTouchBarItem.dismissPopover(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dismissPopover(_:)"))]
    pub fn dismiss_popover(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSPopoverTouchBarItem.makeStandardActivatePopoverGestureRecognizer()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeStandardActivatePopoverGestureRecognizer()")
    )]
    pub fn make_standard_activate_popover_gesture_recognizer(&self) -> NsGestureRecognizer {
        match self.absent {}
    }

    /// `AppKit.NSPopoverTouchBarItem.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
    ) -> NsPopoverTouchBarItem {
        let _ = identifier;
        main.never()
    }

    /// `AppKit.NSPopoverTouchBarItem.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsPopoverTouchBarItem> {
        let _ = coder;
        main.never()
    }
}
