// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPickerTouchBarItem {
    /// `AppKit.NSPickerTouchBarItem.selectionMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionMode"))]
    pub fn selection_mode(&self) -> NsPickerTouchBarItemSelectionMode {
        match self.absent {}
    }

    /// Sets `AppKit.NSPickerTouchBarItem.selectionMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionMode", set))]
    pub fn set_selection_mode(&self, value: NsPickerTouchBarItemSelectionMode) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPickerTouchBarItem.numberOfOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfOptions"))]
    pub fn number_of_options(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSPickerTouchBarItem.numberOfOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfOptions", set))]
    pub fn set_number_of_options(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPickerTouchBarItem.setImage(_:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setImage(_:at:)"))]
    pub fn set_image(&self, image: Option<&NsImage>, index: isize) {
        let _ = (image, index);
        match self.absent {}
    }

    /// `AppKit.NSPickerTouchBarItem.image(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "image(at:)"))]
    pub fn image(&self, index: isize) -> Option<NsImage> {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSPickerTouchBarItem.setLabel(_:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setLabel(_:at:)"))]
    pub fn set_label(&self, label: &str, index: isize) {
        let _ = (label, index);
        match self.absent {}
    }

    /// `AppKit.NSPickerTouchBarItem.label(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "label(at:)"))]
    pub fn label(&self, index: isize) -> Option<String> {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSPickerTouchBarItem.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSPickerTouchBarItem.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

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
    rydshift_tool::apple(raw = "AppKit.NSPickerTouchBarItem.ControlRepresentation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsPickerTouchBarItemControlRepresentation(pub isize);

impl NsPickerTouchBarItemControlRepresentation {
    /// `AppKit.NSPickerTouchBarItem.ControlRepresentation.automatic`.
    pub const AUTOMATIC: NsPickerTouchBarItemControlRepresentation =
        NsPickerTouchBarItemControlRepresentation(0);

    /// `AppKit.NSPickerTouchBarItem.ControlRepresentation.expanded`.
    pub const EXPANDED: NsPickerTouchBarItemControlRepresentation =
        NsPickerTouchBarItemControlRepresentation(1);

    /// `AppKit.NSPickerTouchBarItem.ControlRepresentation.collapsed`.
    pub const COLLAPSED: NsPickerTouchBarItemControlRepresentation =
        NsPickerTouchBarItemControlRepresentation(2);
}

/// `AppKit.NSPickerTouchBarItem.SelectionMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSPickerTouchBarItem.SelectionMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsPickerTouchBarItemSelectionMode(pub isize);

impl NsPickerTouchBarItemSelectionMode {
    /// `AppKit.NSPickerTouchBarItem.SelectionMode.selectOne`.
    pub const SELECT_ONE: NsPickerTouchBarItemSelectionMode = NsPickerTouchBarItemSelectionMode(0);

    /// `AppKit.NSPickerTouchBarItem.SelectionMode.selectAny`.
    pub const SELECT_ANY: NsPickerTouchBarItemSelectionMode = NsPickerTouchBarItemSelectionMode(1);

    /// `AppKit.NSPickerTouchBarItem.SelectionMode.momentary`.
    pub const MOMENTARY: NsPickerTouchBarItemSelectionMode = NsPickerTouchBarItemSelectionMode(2);
}
