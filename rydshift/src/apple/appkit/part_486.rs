// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextView {
    /// Sets `AppKit.NSTextView.isAutomaticDataDetectionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isAutomaticDataDetectionEnabled", set)
    )]
    pub fn set_is_automatic_data_detection_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.toggleAutomaticDataDetection(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "toggleAutomaticDataDetection(_:)")
    )]
    pub fn toggle_automatic_data_detection(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.isAutomaticDashSubstitutionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isAutomaticDashSubstitutionEnabled")
    )]
    pub fn is_automatic_dash_substitution_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.isAutomaticDashSubstitutionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isAutomaticDashSubstitutionEnabled", set)
    )]
    pub fn set_is_automatic_dash_substitution_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.toggleAutomaticDashSubstitution(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "toggleAutomaticDashSubstitution(_:)")
    )]
    pub fn toggle_automatic_dash_substitution(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.isAutomaticTextReplacementEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isAutomaticTextReplacementEnabled")
    )]
    pub fn is_automatic_text_replacement_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.isAutomaticTextReplacementEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isAutomaticTextReplacementEnabled", set)
    )]
    pub fn set_is_automatic_text_replacement_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.toggleAutomaticTextReplacement(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "toggleAutomaticTextReplacement(_:)")
    )]
    pub fn toggle_automatic_text_replacement(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.isAutomaticSpellingCorrectionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isAutomaticSpellingCorrectionEnabled")
    )]
    pub fn is_automatic_spelling_correction_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.isAutomaticSpellingCorrectionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isAutomaticSpellingCorrectionEnabled", set)
    )]
    pub fn set_is_automatic_spelling_correction_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsTextView {
    /// `AppKit.NSTextView.toggleAutomaticSpellingCorrection(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "toggleAutomaticSpellingCorrection(_:)")
    )]
    pub fn toggle_automatic_spelling_correction(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.enabledTextCheckingTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "enabledTextCheckingTypes"))]
    pub fn enabled_text_checking_types(&self) -> u64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.enabledTextCheckingTypes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "enabledTextCheckingTypes", set)
    )]
    pub fn set_enabled_text_checking_types(&self, value: u64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.orderFrontSubstitutionsPanel(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "orderFrontSubstitutionsPanel(_:)")
    )]
    pub fn order_front_substitutions_panel(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.checkTextInSelection(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "checkTextInSelection(_:)"))]
    pub fn check_text_in_selection(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.checkTextInDocument(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "checkTextInDocument(_:)"))]
    pub fn check_text_in_document(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.usesFindPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesFindPanel"))]
    pub fn uses_find_panel(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.usesFindPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesFindPanel", set))]
    pub fn set_uses_find_panel(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.usesFindBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesFindBar"))]
    pub fn uses_find_bar(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.usesFindBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesFindBar", set))]
    pub fn set_uses_find_bar(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
