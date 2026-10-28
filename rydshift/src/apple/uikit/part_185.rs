// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiLabel {
    /// `UIKit.UILabel.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "text"))]
    pub fn text(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "text", set))]
    pub fn set_text(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILabel.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font"))]
    pub fn font(&self) -> Option<UiFont> {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font", set))]
    pub fn set_font(&self, value: Option<&UiFont>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILabel.textColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textColor"))]
    pub fn text_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.textColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textColor", set))]
    pub fn set_text_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILabel.preferredVibrancy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredVibrancy"))]
    pub fn preferred_vibrancy(&self) -> UiLabelVibrancy {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.preferredVibrancy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredVibrancy", set))]
    pub fn set_preferred_vibrancy(&self, value: UiLabelVibrancy) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILabel.shadowColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowColor"))]
    pub fn shadow_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.shadowColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowColor", set))]
    pub fn set_shadow_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }
}

impl UiLabel {
    /// `UIKit.UILabel.shadowOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowOffset"))]
    pub fn shadow_offset(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.shadowOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowOffset", set))]
    pub fn set_shadow_offset(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILabel.textAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textAlignment"))]
    pub fn text_alignment(&self) -> NsTextAlignment {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.textAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textAlignment", set))]
    pub fn set_text_alignment(&self, value: NsTextAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILabel.lineBreakMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakMode"))]
    pub fn line_break_mode(&self) -> NsLineBreakMode {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.lineBreakMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakMode", set))]
    pub fn set_line_break_mode(&self, value: NsLineBreakMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILabel.attributedText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedText"))]
    pub fn attributed_text(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.attributedText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedText", set))]
    pub fn set_attributed_text(&self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILabel.highlightedTextColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "highlightedTextColor"))]
    pub fn highlighted_text_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.highlightedTextColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "highlightedTextColor", set))]
    pub fn set_highlighted_text_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }
}

impl UiLabel {
    /// `UIKit.UILabel.isHighlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighlighted"))]
    pub fn is_highlighted(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.isHighlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighlighted", set))]
    pub fn set_is_highlighted(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILabel.isUserInteractionEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isUserInteractionEnabled"))]
    pub fn is_user_interaction_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.isUserInteractionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isUserInteractionEnabled", set)
    )]
    pub fn set_is_user_interaction_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILabel.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILabel.numberOfLines`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfLines"))]
    pub fn number_of_lines(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.numberOfLines`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfLines", set))]
    pub fn set_number_of_lines(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UILabel.adjustsFontSizeToFitWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "adjustsFontSizeToFitWidth"))]
    pub fn adjusts_font_size_to_fit_width(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UILabel.adjustsFontSizeToFitWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "adjustsFontSizeToFitWidth", set)
    )]
    pub fn set_adjusts_font_size_to_fit_width(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
