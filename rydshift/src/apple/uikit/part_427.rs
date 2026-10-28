// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
        rydshift_tool::apple(static_property = "textDidBeginEditingNotification")
    )]
    pub fn text_did_begin_editing_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UITextView.textDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textDidChangeNotification")
    )]
    pub fn text_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UITextView.textDidEndEditingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textDidEndEditingNotification")
    )]
    pub fn text_did_end_editing_notification(main: MainThread) -> NsNotificationName {
        main.never()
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

impl UiTextView {
    /// Sets `UIKit.UITextView.adjustsFontForContentSizeCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "adjustsFontForContentSizeCategory", set)
    )]
    pub fn set_adjusts_font_for_content_size_category(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextView.findInteraction(_:sessionFor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "findInteraction(_:sessionFor:)")
    )]
    pub fn find_interaction_session_for(
        &self,
        interaction: &UiFindInteraction,
        view: &UiView,
    ) -> Option<UiFindSession> {
        let _ = (interaction, view);
        match self.absent {}
    }

    /// `UIKit.UITextView.findInteraction(_:didBegin:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "findInteraction(_:didBegin:)")
    )]
    pub fn find_interaction_did_begin(
        &self,
        interaction: &UiFindInteraction,
        session: &UiFindSession,
    ) {
        let _ = (interaction, session);
        match self.absent {}
    }

    /// `UIKit.UITextView.findInteraction(_:didEnd:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "findInteraction(_:didEnd:)"))]
    pub fn find_interaction_did_end(
        &self,
        interaction: &UiFindInteraction,
        session: &UiFindSession,
    ) {
        let _ = (interaction, session);
        match self.absent {}
    }

    /// `UIKit.UITextView.hasText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasText"))]
    pub fn has_text(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UITextView.insertText(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertText(_:)"))]
    pub fn insert_text(&self, text: &str) {
        let _ = text;
        match self.absent {}
    }

    /// `UIKit.UITextView.deleteBackward()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deleteBackward()"))]
    pub fn delete_backward(&self) {
        match self.absent {}
    }

    /// `UIKit.UITextView.sizingRule`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sizingRule"))]
    pub fn sizing_rule(&self) -> UiLetterformAwareSizingRule {
        match self.absent {}
    }

    /// Sets `UIKit.UITextView.sizingRule`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sizingRule", set))]
    pub fn set_sizing_rule(&self, value: UiLetterformAwareSizingRule) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextView.textDragDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textDragDelegate"))]
    pub fn text_drag_delegate(&self) -> Option<AnyUiTextDragDelegate> {
        match self.absent {}
    }
}
