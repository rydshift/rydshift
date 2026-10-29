// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiTextView {
    /// Sets `UIKit.UITextView.textDragDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textDragDelegate", set))]
    pub fn set_text_drag_delegate(&self, value: Option<&AnyUiTextDragDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextView.textDragInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textDragInteraction"))]
    pub fn text_drag_interaction(&self) -> Option<UiDragInteraction> {
        match self.absent {}
    }

    /// `UIKit.UITextView.isTextDragActive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTextDragActive"))]
    pub fn is_text_drag_active(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UITextView.textDragOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textDragOptions"))]
    pub fn text_drag_options(&self) -> UiTextDragOptions {
        match self.absent {}
    }

    /// Sets `UIKit.UITextView.textDragOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textDragOptions", set))]
    pub fn set_text_drag_options(&self, value: UiTextDragOptions) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextView.textDropDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textDropDelegate"))]
    pub fn text_drop_delegate(&self) -> Option<AnyUiTextDropDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextView.textDropDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textDropDelegate", set))]
    pub fn set_text_drop_delegate(&self, value: Option<&AnyUiTextDropDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextView.textDropInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textDropInteraction"))]
    pub fn text_drop_interaction(&self) -> Option<UiDropInteraction> {
        match self.absent {}
    }

    /// `UIKit.UITextView.isTextDropActive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTextDropActive"))]
    pub fn is_text_drop_active(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UITextView.text(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "text(in:)"))]
    pub fn text_in(&self, range: &UiTextRange) -> Option<String> {
        let _ = range;
        match self.absent {}
    }
}
