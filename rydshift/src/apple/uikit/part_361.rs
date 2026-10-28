// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextView {
    /// Sets `UIKit.UITextView.attributedText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedText", set))]
    pub fn set_attributed_text(&self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextView.scrollRangeToVisible(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollRangeToVisible(_:)"))]
    pub fn scroll_range_to_visible(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `UIKit.UITextView.inputView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inputView"))]
    pub fn input_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextView.inputView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inputView", set))]
    pub fn set_input_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextView.inputAccessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inputAccessoryView"))]
    pub fn input_accessory_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextView.inputAccessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inputAccessoryView", set))]
    pub fn set_input_accessory_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextView.clearsOnInsertion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clearsOnInsertion"))]
    pub fn clears_on_insertion(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITextView.clearsOnInsertion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clearsOnInsertion", set))]
    pub fn set_clears_on_insertion(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextView.init(frame:textContainer:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:textContainer:)"))]
    pub fn with_frame_text_container(
        main: MainThread,
        frame: CgRect,
        text_container: Option<&NsTextContainer>,
    ) -> UiTextView {
        let _ = (frame, text_container);
        main.never()
    }

    /// `UIKit.UITextView.init(usingTextLayoutManager:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(usingTextLayoutManager:)"))]
    pub fn with_using_text_layout_manager(
        main: MainThread,
        using_text_layout_manager: bool,
    ) -> UiTextView {
        let _ = using_text_layout_manager;
        main.never()
    }
}

impl UiTextView {
    /// `UIKit.UITextView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiTextView> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UITextView.textContainer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContainer"))]
    pub fn text_container(&self) -> NsTextContainer {
        match self.absent {}
    }

    /// `UIKit.UITextView.textContainerInset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContainerInset"))]
    pub fn text_container_inset(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// Sets `UIKit.UITextView.textContainerInset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContainerInset", set))]
    pub fn set_text_container_inset(&self, value: &UiEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextView.textLayoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLayoutManager"))]
    pub fn text_layout_manager(&self) -> Option<NsTextLayoutManager> {
        match self.absent {}
    }

    /// `UIKit.UITextView.layoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutManager"))]
    pub fn layout_manager(&self) -> NsLayoutManager {
        match self.absent {}
    }

    /// `UIKit.UITextView.textStorage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textStorage"))]
    pub fn text_storage(&self) -> NsTextStorage {
        match self.absent {}
    }

    /// `UIKit.UITextView.usesStandardTextScaling`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesStandardTextScaling"))]
    pub fn uses_standard_text_scaling(&self) -> bool {
        match self.absent {}
    }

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
}

impl UiTextView {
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
    pub fn set_allowed_writing_tools_result_options(&self, value: &UiWritingToolsResultOptions) {
        let _ = value;
        match self.absent {}
    }
}
