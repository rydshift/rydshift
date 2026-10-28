// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPickerTouchBarItem {
    /// `AppKit.NSPickerTouchBarItem.controlRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "controlRepresentation"))]
    pub fn control_representation(&self) -> NsPickerTouchBarItemControlRepresentation {
        match self.absent {}
    }

    /// Sets `AppKit.NSPickerTouchBarItem.controlRepresentation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "controlRepresentation", set)
    )]
    pub fn set_control_representation(&self, value: NsPickerTouchBarItemControlRepresentation) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPickerTouchBarItem.collapsedRepresentationLabel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "collapsedRepresentationLabel")
    )]
    pub fn collapsed_representation_label(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSPickerTouchBarItem.collapsedRepresentationLabel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "collapsedRepresentationLabel", set)
    )]
    pub fn set_collapsed_representation_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPickerTouchBarItem.collapsedRepresentationImage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "collapsedRepresentationImage")
    )]
    pub fn collapsed_representation_image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPickerTouchBarItem.collapsedRepresentationImage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "collapsedRepresentationImage", set)
    )]
    pub fn set_collapsed_representation_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPickerTouchBarItem.selectedIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedIndex"))]
    pub fn selected_index(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSPickerTouchBarItem.selectedIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedIndex", set))]
    pub fn set_selected_index(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPickerTouchBarItem.selectionColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionColor"))]
    pub fn selection_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPickerTouchBarItem.selectionColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionColor", set))]
    pub fn set_selection_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }
}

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
