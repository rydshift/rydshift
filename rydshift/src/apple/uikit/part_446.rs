// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextView {
    /// Sets `UIKit.UITextView.usesStandardTextScaling`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "usesStandardTextScaling", set)
    )]
    pub fn set_uses_standard_text_scaling(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextView.findInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "findInteraction"))]
    pub fn find_interaction(&self) -> Option<UiFindInteraction> {
        match self.absent {}
    }

    /// `UIKit.UITextView.isFindInteractionEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFindInteractionEnabled"))]
    pub fn is_find_interaction_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITextView.isFindInteractionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isFindInteractionEnabled", set)
    )]
    pub fn set_is_find_interaction_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextView.borderStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "borderStyle"))]
    pub fn border_style(&self) -> UiTextViewBorderStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UITextView.borderStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "borderStyle", set))]
    pub fn set_border_style(&self, value: UiTextViewBorderStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextView.drawTextHighlightBackground(for:origin:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "drawTextHighlightBackground(for:origin:)")
    )]
    pub fn draw_text_highlight_background(&self, text_range: &NsTextRange, origin: CgPoint) {
        let _ = (text_range, origin);
        match self.absent {}
    }

    /// `UIKit.UITextView.isWritingToolsActive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isWritingToolsActive"))]
    pub fn is_writing_tools_active(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UITextView.writingToolsBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "writingToolsBehavior"))]
    pub fn writing_tools_behavior(&self) -> UiWritingToolsBehavior {
        match self.absent {}
    }

    /// Sets `UIKit.UITextView.writingToolsBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "writingToolsBehavior", set))]
    pub fn set_writing_tools_behavior(&self, value: UiWritingToolsBehavior) {
        let _ = value;
        match self.absent {}
    }
}

impl UiTextView {
    /// `UIKit.UITextView.allowedWritingToolsResultOptions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowedWritingToolsResultOptions")
    )]
    pub fn allowed_writing_tools_result_options(&self) -> UiWritingToolsResultOptions {
        match self.absent {}
    }

    /// Sets `UIKit.UITextView.allowedWritingToolsResultOptions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowedWritingToolsResultOptions", set)
    )]
    pub fn set_allowed_writing_tools_result_options(&self, value: UiWritingToolsResultOptions) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextView.textFormattingConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "textFormattingConfiguration", available = "iOS 18.0")
    )]
    pub fn text_formatting_configuration(
        &self,
    ) -> Option<UiTextFormattingViewControllerConfiguration> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextView.textFormattingConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "textFormattingConfiguration",
            set,
            available = "iOS 18.0"
        )
    )]
    pub fn set_text_formatting_configuration(
        &self,
        value: Option<&UiTextFormattingViewControllerConfiguration>,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextView.textDidBeginEditingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textDidBeginEditingNotification", nonisolated)
    )]
    pub fn text_did_begin_editing_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UITextView.textDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textDidChangeNotification", nonisolated)
    )]
    pub fn text_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UITextView.textDidEndEditingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textDidEndEditingNotification", nonisolated)
    )]
    pub fn text_did_end_editing_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UITextView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiTextView {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UITextView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTextView {
        main.never()
    }

    /// `UIKit.UITextView.adjustsFontForContentSizeCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "adjustsFontForContentSizeCategory")
    )]
    pub fn adjusts_font_for_content_size_category(&self) -> bool {
        match self.absent {}
    }
}
