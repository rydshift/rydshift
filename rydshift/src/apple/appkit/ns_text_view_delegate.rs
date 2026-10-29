// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTextViewDelegate`, which a type conforms to through an adapter: `AnyNsTextViewDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSTextViewDelegate"))]
pub trait NsTextViewDelegate: Sized + 'static {
    /// `AppKit.NSTextViewDelegate.textDidBeginEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textDidBeginEditing(_:)")
    )]
    fn text_did_begin_editing(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSTextViewDelegate.textDidChange(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "textDidChange(_:)"))]
    fn text_did_change(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSTextViewDelegate.textDidEndEditing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "textDidEndEditing(_:)"))]
    fn text_did_end_editing(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSTextViewDelegate.textShouldBeginEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textShouldBeginEditing(_:)")
    )]
    fn text_should_begin_editing(&self, main: MainThread, text_object: NsText) -> bool {
        let _ = text_object;
        main.never()
    }

    /// `AppKit.NSTextViewDelegate.textShouldEndEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textShouldEndEditing(_:)")
    )]
    fn text_should_end_editing(&self, main: MainThread, text_object: NsText) -> bool {
        let _ = text_object;
        main.never()
    }

    /// `AppKit.NSTextViewDelegate.textView(_:candidates:forSelectedRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textView(_:candidates:forSelectedRange:)")
    )]
    fn text_view_candidates_for_selected_range(
        &self,
        main: MainThread,
        text_view: NsTextView,
        candidates: Vec<NsTextCheckingResult>,
        selected_range: NsRange,
    ) -> Vec<NsTextCheckingResult> {
        let _ = (text_view, candidates, selected_range);
        main.never()
    }

    /// `AppKit.NSTextViewDelegate.textView(_:clickedOn:in:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textView(_:clickedOn:in:at:)")
    )]
    fn text_view_clicked_on_in_at(
        &self,
        main: MainThread,
        text_view: NsTextView,
        cell: AnyNsTextAttachmentCellProtocol,
        cell_frame: CgRect,
        char_index: isize,
    ) {
        let _ = (text_view, cell, cell_frame, char_index);
        main.never()
    }

    /// `AppKit.NSTextViewDelegate.textViewDidChangeSelection(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textViewDidChangeSelection(_:)")
    )]
    fn text_view_did_change_selection(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSTextViewDelegate.textViewDidChangeTypingAttributes(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textViewDidChangeTypingAttributes(_:)")
    )]
    fn text_view_did_change_typing_attributes(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSTextViewDelegate.textView(_:doubleClickedOn:in:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textView(_:doubleClickedOn:in:at:)")
    )]
    fn text_view_double_clicked_on_in_at(
        &self,
        main: MainThread,
        text_view: NsTextView,
        cell: AnyNsTextAttachmentCellProtocol,
        cell_frame: CgRect,
        char_index: isize,
    ) {
        let _ = (text_view, cell, cell_frame, char_index);
        main.never()
    }

    /// `AppKit.NSTextViewDelegate.textView(_:draggedCell:in:event:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textView(_:draggedCell:in:event:at:)")
    )]
    fn text_view_dragged_cell_in_event_at(
        &self,
        main: MainThread,
        view: NsTextView,
        cell: AnyNsTextAttachmentCellProtocol,
        rect: CgRect,
        event: NsEvent,
        char_index: isize,
    ) {
        let _ = (view, cell, rect, event, char_index);
        main.never()
    }

    /// `AppKit.NSTextViewDelegate.textView(_:menu:for:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textView(_:menu:for:at:)")
    )]
    fn text_view_menu_for_at(
        &self,
        main: MainThread,
        view: NsTextView,
        menu: NsMenu,
        event: NsEvent,
        char_index: isize,
    ) -> Option<NsMenu> {
        let _ = (view, menu, event, char_index);
        main.never()
    }

    /// `AppKit.NSTextViewDelegate.textView(_:shouldChangeTextInRanges:replacementStrings:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "textView(_:shouldChangeTextInRanges:replacementStrings:)"
        )
    )]
    fn text_view_should_change_text_in_ranges_replacement_strings(
        &self,
        main: MainThread,
        text_view: NsTextView,
        affected_ranges: Vec<NsValue>,
        replacement_strings: Option<Vec<String>>,
    ) -> bool {
        let _ = (text_view, affected_ranges, replacement_strings);
        main.never()
    }

    /// `AppKit.NSTextViewDelegate.textView(_:shouldChangeTextIn:replacementString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textView(_:shouldChangeTextIn:replacementString:)")
    )]
    fn text_view_should_change_text_in_replacement_string(
        &self,
        main: MainThread,
        text_view: NsTextView,
        affected_char_range: NsRange,
        replacement_string: Option<String>,
    ) -> bool {
        let _ = (text_view, affected_char_range, replacement_string);
        main.never()
    }

    /// `AppKit.NSTextViewDelegate.textView(_:shouldSelectCandidateAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textView(_:shouldSelectCandidateAt:)")
    )]
    fn text_view_should_select_candidate_at(
        &self,
        main: MainThread,
        text_view: NsTextView,
        index: isize,
    ) -> bool {
        let _ = (text_view, index);
        main.never()
    }

    /// `AppKit.NSTextViewDelegate.textView(_:shouldSetSpellingState:range:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textView(_:shouldSetSpellingState:range:)")
    )]
    fn text_view_should_set_spelling_state_range(
        &self,
        main: MainThread,
        text_view: NsTextView,
        value: isize,
        affected_char_range: NsRange,
    ) -> isize {
        let _ = (text_view, value, affected_char_range);
        main.never()
    }

    /// `AppKit.NSTextViewDelegate.textView(_:shouldUpdateTouchBarItemIdentifiers:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textView(_:shouldUpdateTouchBarItemIdentifiers:)")
    )]
    fn text_view_should_update_touch_bar_item_identifiers(
        &self,
        main: MainThread,
        text_view: NsTextView,
        identifiers: Vec<NsTouchBarItemIdentifier>,
    ) -> Vec<NsTouchBarItemIdentifier> {
        let _ = (text_view, identifiers);
        main.never()
    }

    /// `AppKit.NSTextViewDelegate.textView(_:urlForContentsOf:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textView(_:urlForContentsOf:at:)")
    )]
    fn text_view_url_for_contents_of_at(
        &self,
        main: MainThread,
        text_view: NsTextView,
        text_attachment: NsTextAttachment,
        char_index: isize,
    ) -> Option<Url> {
        let _ = (text_view, text_attachment, char_index);
        main.never()
    }

    /// `AppKit.NSTextViewDelegate.textView(_:willChangeSelectionFromCharacterRange:toCharacterRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "textView(_:willChangeSelectionFromCharacterRange:toCharacterRange:)"
        )
    )]
    fn text_view_will_change_selection_from_character_range_to_character_range(
        &self,
        main: MainThread,
        text_view: NsTextView,
        old_selected_char_range: NsRange,
        new_selected_char_range: NsRange,
    ) -> NsRange {
        let _ = (text_view, old_selected_char_range, new_selected_char_range);
        main.never()
    }

    /// `AppKit.NSTextViewDelegate.textView(_:willChangeSelectionFromCharacterRanges:toCharacterRanges:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "textView(_:willChangeSelectionFromCharacterRanges:toCharacterRanges:)"
        )
    )]
    fn text_view_will_change_selection_from_character_ranges_to_character_ranges(
        &self,
        main: MainThread,
        text_view: NsTextView,
        old_selected_char_ranges: Vec<NsValue>,
        new_selected_char_ranges: Vec<NsValue>,
    ) -> Vec<NsValue> {
        let _ = (
            text_view,
            old_selected_char_ranges,
            new_selected_char_ranges,
        );
        main.never()
    }

    /// `AppKit.NSTextViewDelegate.textView(_:willDisplayToolTip:forCharacterAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textView(_:willDisplayToolTip:forCharacterAt:)")
    )]
    fn text_view_will_display_tool_tip_for_character_at(
        &self,
        main: MainThread,
        text_view: NsTextView,
        tooltip: String,
        character_index: isize,
    ) -> Option<String> {
        let _ = (text_view, tooltip, character_index);
        main.never()
    }

    /// `AppKit.NSTextViewDelegate.textView(_:writablePasteboardTypesFor:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textView(_:writablePasteboardTypesFor:at:)")
    )]
    fn text_view_writable_pasteboard_types_for_at(
        &self,
        main: MainThread,
        view: NsTextView,
        cell: AnyNsTextAttachmentCellProtocol,
        char_index: isize,
    ) -> Vec<NsPasteboardPasteboardType> {
        let _ = (view, cell, char_index);
        main.never()
    }

    /// `AppKit.NSTextViewDelegate.textView(_:write:at:to:type:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textView(_:write:at:to:type:)")
    )]
    fn text_view_write_at_to_type(
        &self,
        main: MainThread,
        view: NsTextView,
        cell: AnyNsTextAttachmentCellProtocol,
        char_index: isize,
        pboard: NsPasteboard,
        type_: NsPasteboardPasteboardType,
    ) -> bool {
        let _ = (view, cell, char_index, pboard, type_);
        main.never()
    }

    /// `AppKit.NSTextViewDelegate.textViewWritingToolsDidEnd(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textViewWritingToolsDidEnd(_:)")
    )]
    fn text_view_writing_tools_did_end(&self, main: MainThread, text_view: NsTextView) {
        let _ = text_view;
        main.never()
    }

    /// `AppKit.NSTextViewDelegate.textView(_:writingToolsIgnoredRangesInEnclosingRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "textView(_:writingToolsIgnoredRangesInEnclosingRange:)"
        )
    )]
    fn text_view_writing_tools_ignored_ranges_in_enclosing_range(
        &self,
        main: MainThread,
        text_view: NsTextView,
        enclosing_range: NsRange,
    ) -> Vec<NsValue> {
        let _ = (text_view, enclosing_range);
        main.never()
    }

    /// `AppKit.NSTextViewDelegate.textViewWritingToolsWillBegin(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textViewWritingToolsWillBegin(_:)")
    )]
    fn text_view_writing_tools_will_begin(&self, main: MainThread, text_view: NsTextView) {
        let _ = text_view;
        main.never()
    }

    /// `AppKit.NSTextViewDelegate.undoManager(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "undoManager(for:)"))]
    fn undo_manager(&self, main: MainThread, view: NsTextView) -> Option<UndoManager> {
        let _ = view;
        main.never()
    }
}
