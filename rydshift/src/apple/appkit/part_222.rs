// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPickerTouchBarItem {
    /// `AppKit.NSPickerTouchBarItem.setEnabled(_:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setEnabled(_:at:)"))]
    pub fn set_enabled(&self, enabled: bool, index: isize) {
        let _ = (enabled, index);
        match self.absent {}
    }

    /// `AppKit.NSPickerTouchBarItem.isEnabled(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEnabled(at:)"))]
    pub fn is_enabled_at(&self, index: isize) -> bool {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSPickerTouchBarItem.customizationLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customizationLabel"))]
    pub fn customization_label(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPickerTouchBarItem.customizationLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customizationLabel", set))]
    pub fn set_customization_label(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPickerTouchBarItem.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
    ) -> NsPickerTouchBarItem {
        let _ = identifier;
        main.never()
    }

    /// `AppKit.NSPickerTouchBarItem.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsPickerTouchBarItem> {
        let _ = coder;
        main.never()
    }
}

/// `AppKit.NSPickerTouchBarItem.ControlRepresentation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSPickerTouchBarItem.ControlRepresentation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsPickerTouchBarItemControlRepresentation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "expanded"))]
    Expanded,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "collapsed"))]
    Collapsed,
}

/// `AppKit.NSPickerTouchBarItem.SelectionMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSPickerTouchBarItem.SelectionMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsPickerTouchBarItemSelectionMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "selectOne"))]
    SelectOne,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "selectAny"))]
    SelectAny,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "momentary"))]
    Momentary,
}

/// `AppKit.NSPopUpButton`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSPopUpButton", main_actor)
)]
pub struct NsPopUpButton {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsPopUpButton {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsPopUpButton {
    /// The value as a `AppKit.NSButton`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_button(&self) -> NsButton {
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

    /// The value, where `object` is a `AppKit.NSPopUpButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPopUpButton> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPopUpButton) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsPopUpButton {
    /// `AppKit.NSPopUpButton.init(title:image:pullDownMenu:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(title:image:pullDownMenu:)")
    )]
    pub fn with_title_image_pull_down_menu(
        main: MainThread,
        title: &str,
        image: Option<&NsImage>,
        pull_down_menu: &NsMenu,
    ) -> NsPopUpButton {
        let _ = (title, image, pull_down_menu);
        main.never()
    }

    /// `AppKit.NSPopUpButton.init(image:pullDownMenu:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(image:pullDownMenu:)"))]
    pub fn with_image_pull_down_menu(
        main: MainThread,
        image: &NsImage,
        pull_down_menu: &NsMenu,
    ) -> NsPopUpButton {
        let _ = (image, pull_down_menu);
        main.never()
    }

    /// `AppKit.NSPopUpButton.init(frame:pullsDown:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:pullsDown:)"))]
    pub fn with_frame_pulls_down(
        main: MainThread,
        button_frame: CgRect,
        flag: bool,
    ) -> NsPopUpButton {
        let _ = (button_frame, flag);
        main.never()
    }

    /// `AppKit.NSPopUpButton.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu"))]
    pub fn menu(&self) -> Option<NsMenu> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopUpButton.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu", set))]
    pub fn set_menu(&self, value: Option<&NsMenu>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.pullsDown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pullsDown"))]
    pub fn pulls_down(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopUpButton.pullsDown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pullsDown", set))]
    pub fn set_pulls_down(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.autoenablesItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autoenablesItems"))]
    pub fn autoenables_items(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSPopUpButton.autoenablesItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autoenablesItems", set))]
    pub fn set_autoenables_items(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPopUpButton.usesItemFromMenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesItemFromMenu"))]
    pub fn uses_item_from_menu(&self) -> bool {
        match self.absent {}
    }
}
