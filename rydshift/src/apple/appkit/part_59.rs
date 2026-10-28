// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsButton {
    /// `AppKit.NSButton.alternateImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternateImage"))]
    pub fn alternate_image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.alternateImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternateImage", set))]
    pub fn set_alternate_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.imagePosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imagePosition"))]
    pub fn image_position(&self) -> NsControlImagePosition {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.imagePosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imagePosition", set))]
    pub fn set_image_position(&self, value: NsControlImagePosition) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.imageScaling`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageScaling"))]
    pub fn image_scaling(&self) -> NsImageScaling {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.imageScaling`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageScaling", set))]
    pub fn set_image_scaling(&self, value: NsImageScaling) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.imageHugsTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageHugsTitle"))]
    pub fn image_hugs_title(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.imageHugsTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageHugsTitle", set))]
    pub fn set_image_hugs_title(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.symbolConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "symbolConfiguration"))]
    pub fn symbol_configuration(&self) -> Option<NsImageSymbolConfiguration> {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.symbolConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "symbolConfiguration", set))]
    pub fn set_symbol_configuration(&self, value: Option<&NsImageSymbolConfiguration>) {
        let _ = value;
        match self.absent {}
    }
}

impl NsButton {
    /// `AppKit.NSButton.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state"))]
    pub fn state(&self) -> NsControlStateValue {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state", set))]
    pub fn set_state(&self, value: &NsControlStateValue) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.allowsMixedState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsMixedState"))]
    pub fn allows_mixed_state(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.allowsMixedState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsMixedState", set))]
    pub fn set_allows_mixed_state(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.setNextState()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setNextState()"))]
    pub fn set_next_state(&self) {
        match self.absent {}
    }

    /// `AppKit.NSButton.highlight(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "highlight(_:)"))]
    pub fn highlight(&self, flag: bool) {
        let _ = flag;
        match self.absent {}
    }

    /// `AppKit.NSButton.keyEquivalent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyEquivalent"))]
    pub fn key_equivalent(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.keyEquivalent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyEquivalent", set))]
    pub fn set_key_equivalent(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButton.keyEquivalentModifierMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyEquivalentModifierMask"))]
    pub fn key_equivalent_modifier_mask(&self) -> NsEventModifierFlags {
        match self.absent {}
    }

    /// Sets `AppKit.NSButton.keyEquivalentModifierMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "keyEquivalentModifierMask", set)
    )]
    pub fn set_key_equivalent_modifier_mask(&self, value: &NsEventModifierFlags) {
        let _ = value;
        match self.absent {}
    }
}

impl NsButton {
    /// `AppKit.NSButton.performKeyEquivalent(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "performKeyEquivalent(with:)"))]
    pub fn perform_key_equivalent(&self, key: &NsEvent) -> bool {
        let _ = key;
        match self.absent {}
    }

    /// `AppKit.NSButton.compress(withPrioritizedCompressionOptions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "compress(withPrioritizedCompressionOptions:)")
    )]
    pub fn compress(&self, prioritized_options: &[&NsUserInterfaceCompressionOptions]) {
        let _ = prioritized_options;
        match self.absent {}
    }

    /// `AppKit.NSButton.minimumSize(withPrioritizedCompressionOptions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "minimumSize(withPrioritizedCompressionOptions:)")
    )]
    pub fn minimum_size(
        &self,
        prioritized_options: &[&NsUserInterfaceCompressionOptions],
    ) -> CgSize {
        let _ = prioritized_options;
        match self.absent {}
    }

    /// `AppKit.NSButton.activeCompressionOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "activeCompressionOptions"))]
    pub fn active_compression_options(&self) -> NsUserInterfaceCompressionOptions {
        match self.absent {}
    }

    /// `AppKit.NSButton.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsButton {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSButton.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsButton> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSButton.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsButton {
        main.never()
    }
}

/// `AppKit.NSButton.ButtonType`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSButton.ButtonType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsButtonButtonType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "momentaryLight"))]
    MomentaryLight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "pushOnPushOff"))]
    PushOnPushOff,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "toggle"))]
    Toggle,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "switch"))]
    Switch,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "radio"))]
    Radio,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "momentaryChange"))]
    MomentaryChange,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "onOff"))]
    OnOff,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "momentaryPushIn"))]
    MomentaryPushIn,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "accelerator"))]
    Accelerator,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "multiLevelAccelerator"))]
    MultiLevelAccelerator,
}
