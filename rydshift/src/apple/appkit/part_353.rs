// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextView {
    /// Sets `AppKit.NSTextView.inlinePredictionType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inlinePredictionType", set))]
    pub fn set_inline_prediction_type(&self, value: NsTextInputTraitType) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.mathExpressionCompletionType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "mathExpressionCompletionType")
    )]
    pub fn math_expression_completion_type(&self) -> NsTextInputTraitType {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.mathExpressionCompletionType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "mathExpressionCompletionType", set)
    )]
    pub fn set_math_expression_completion_type(&self, value: NsTextInputTraitType) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.toggleQuickLookPreviewPanel(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "toggleQuickLookPreviewPanel(_:)")
    )]
    pub fn toggle_quick_look_preview_panel(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.updateQuickLookPreviewPanel()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "updateQuickLookPreviewPanel()")
    )]
    pub fn update_quick_look_preview_panel(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextView.orderFrontSharingServicePicker(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "orderFrontSharingServicePicker(_:)")
    )]
    pub fn order_front_sharing_service_picker(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.isAutomaticTextCompletionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isAutomaticTextCompletionEnabled")
    )]
    pub fn is_automatic_text_completion_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.isAutomaticTextCompletionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isAutomaticTextCompletionEnabled", set)
    )]
    pub fn set_is_automatic_text_completion_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.toggleAutomaticTextCompletion(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "toggleAutomaticTextCompletion(_:)")
    )]
    pub fn toggle_automatic_text_completion(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.allowsCharacterPickerTouchBarItem`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsCharacterPickerTouchBarItem")
    )]
    pub fn allows_character_picker_touch_bar_item(&self) -> bool {
        match self.absent {}
    }
}

impl NsTextView {
    /// Sets `AppKit.NSTextView.allowsCharacterPickerTouchBarItem`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsCharacterPickerTouchBarItem", set)
    )]
    pub fn set_allows_character_picker_touch_bar_item(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.updateTouchBarItemIdentifiers()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "updateTouchBarItemIdentifiers()")
    )]
    pub fn update_touch_bar_item_identifiers(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextView.updateTextTouchBarItems()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateTextTouchBarItems()"))]
    pub fn update_text_touch_bar_items(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextView.updateCandidates()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateCandidates()"))]
    pub fn update_candidates(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextView.scrollableTextView()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "scrollableTextView()"))]
    pub fn scrollable_text_view(main: MainThread) -> NsScrollView {
        main.never()
    }

    /// `AppKit.NSTextView.fieldEditor()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "fieldEditor()"))]
    pub fn field_editor(main: MainThread) -> NsTextView {
        main.never()
    }

    /// `AppKit.NSTextView.scrollableDocumentContentTextView()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "scrollableDocumentContentTextView()")
    )]
    pub fn scrollable_document_content_text_view(main: MainThread) -> NsScrollView {
        main.never()
    }

    /// `AppKit.NSTextView.scrollablePlainDocumentContentTextView()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "scrollablePlainDocumentContentTextView()")
    )]
    pub fn scrollable_plain_document_content_text_view(main: MainThread) -> NsScrollView {
        main.never()
    }

    /// `AppKit.NSTextView.drawTextHighlightBackground(for:origin:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "drawTextHighlightBackground(for:origin:)")
    )]
    pub fn draw_text_highlight_background(&self, text_range: &NsTextRange, origin: CgPoint) {
        let _ = (text_range, origin);
        match self.absent {}
    }

    /// `AppKit.NSTextView.highlight(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "highlight(_:)"))]
    pub fn highlight(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}

impl NsTextView {
    /// `AppKit.NSTextView.willChangeNotifyingTextViewNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willChangeNotifyingTextViewNotification")
    )]
    pub fn will_change_notifying_text_view_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSTextView.didChangeSelectionNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeSelectionNotification")
    )]
    pub fn did_change_selection_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSTextView.didChangeTypingAttributesNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeTypingAttributesNotification")
    )]
    pub fn did_change_typing_attributes_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSTextView.willSwitchToNSLayoutManagerNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willSwitchToNSLayoutManagerNotification")
    )]
    pub fn will_switch_to_ns_layout_manager_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSTextView.didSwitchToNSLayoutManagerNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didSwitchToNSLayoutManagerNotification")
    )]
    pub fn did_switch_to_ns_layout_manager_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSTextView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsTextView {
        main.never()
    }
}
