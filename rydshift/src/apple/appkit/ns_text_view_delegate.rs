// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTextViewDelegate`, which a type conforms to through an adapter: `AnyNsTextViewDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSTextViewDelegate"))]
pub trait NsTextViewDelegate: Sized + 'static {
    optional_requirement!("textDidBeginEditing(_:)" fn text_did_begin_editing(&self, main: MainThread, notification: Notification));
    optional_requirement!("textDidChange(_:)" fn text_did_change(&self, main: MainThread, notification: Notification));
    optional_requirement!("textDidEndEditing(_:)" fn text_did_end_editing(&self, main: MainThread, notification: Notification));
    optional_requirement!("textShouldBeginEditing(_:)" fn text_should_begin_editing(&self, main: MainThread, text_object: NsText) -> bool);
    optional_requirement!("textShouldEndEditing(_:)" fn text_should_end_editing(&self, main: MainThread, text_object: NsText) -> bool);
    optional_requirement!("textView(_:candidates:forSelectedRange:)" fn text_view_candidates_for_selected_range(&self, main: MainThread, text_view: NsTextView, candidates: Vec<NsTextCheckingResult>, selected_range: NsRange) -> Vec<NsTextCheckingResult>);
    optional_requirement!("textView(_:clickedOn:in:at:)" fn text_view_clicked_on_in_at(&self, main: MainThread, text_view: NsTextView, cell: AnyNsTextAttachmentCellProtocol, cell_frame: CgRect, char_index: isize));
    optional_requirement!("textViewDidChangeSelection(_:)" fn text_view_did_change_selection(&self, main: MainThread, notification: Notification));
    optional_requirement!("textViewDidChangeTypingAttributes(_:)" fn text_view_did_change_typing_attributes(&self, main: MainThread, notification: Notification));
    optional_requirement!("textView(_:doubleClickedOn:in:at:)" fn text_view_double_clicked_on_in_at(&self, main: MainThread, text_view: NsTextView, cell: AnyNsTextAttachmentCellProtocol, cell_frame: CgRect, char_index: isize));
    optional_requirement!("textView(_:draggedCell:in:event:at:)" fn text_view_dragged_cell_in_event_at(&self, main: MainThread, view: NsTextView, cell: AnyNsTextAttachmentCellProtocol, rect: CgRect, event: NsEvent, char_index: isize));
    optional_requirement!("textView(_:menu:for:at:)" fn text_view_menu_for_at(&self, main: MainThread, view: NsTextView, menu: NsMenu, event: NsEvent, char_index: isize) -> Option<NsMenu>);
    optional_requirement!("textView(_:shouldChangeTextInRanges:replacementStrings:)" fn text_view_should_change_text_in_ranges_replacement_strings(&self, main: MainThread, text_view: NsTextView, affected_ranges: Vec<NsValue>, replacement_strings: Option<Vec<String>>) -> bool);
    optional_requirement!("textView(_:shouldChangeTextIn:replacementString:)" fn text_view_should_change_text_in_replacement_string(&self, main: MainThread, text_view: NsTextView, affected_char_range: NsRange, replacement_string: Option<String>) -> bool);
    optional_requirement!("textView(_:shouldSelectCandidateAt:)" fn text_view_should_select_candidate_at(&self, main: MainThread, text_view: NsTextView, index: isize) -> bool);
    optional_requirement!("textView(_:shouldSetSpellingState:range:)" fn text_view_should_set_spelling_state_range(&self, main: MainThread, text_view: NsTextView, value: isize, affected_char_range: NsRange) -> isize);
    optional_requirement!("textView(_:shouldUpdateTouchBarItemIdentifiers:)" fn text_view_should_update_touch_bar_item_identifiers(&self, main: MainThread, text_view: NsTextView, identifiers: Vec<NsTouchBarItemIdentifier>) -> Vec<NsTouchBarItemIdentifier>);
    optional_requirement!("textView(_:urlForContentsOf:at:)" fn text_view_url_for_contents_of_at(&self, main: MainThread, text_view: NsTextView, text_attachment: NsTextAttachment, char_index: isize) -> Option<Url>);
    optional_requirement!("textView(_:willChangeSelectionFromCharacterRange:toCharacterRange:)" fn text_view_will_change_selection_from_character_range_to_character_range(&self, main: MainThread, text_view: NsTextView, old_selected_char_range: NsRange, new_selected_char_range: NsRange) -> NsRange);
    optional_requirement!("textView(_:willChangeSelectionFromCharacterRanges:toCharacterRanges:)" fn text_view_will_change_selection_from_character_ranges_to_character_ranges(&self, main: MainThread, text_view: NsTextView, old_selected_char_ranges: Vec<NsValue>, new_selected_char_ranges: Vec<NsValue>) -> Vec<NsValue>);
    optional_requirement!("textView(_:willDisplayToolTip:forCharacterAt:)" fn text_view_will_display_tool_tip_for_character_at(&self, main: MainThread, text_view: NsTextView, tooltip: String, character_index: isize) -> Option<String>);
    optional_requirement!("textView(_:writablePasteboardTypesFor:at:)" fn text_view_writable_pasteboard_types_for_at(&self, main: MainThread, view: NsTextView, cell: AnyNsTextAttachmentCellProtocol, char_index: isize) -> Vec<NsPasteboardPasteboardType>);
    optional_requirement!("textView(_:write:at:to:type:)" fn text_view_write_at_to_type(&self, main: MainThread, view: NsTextView, cell: AnyNsTextAttachmentCellProtocol, char_index: isize, pboard: NsPasteboard, type_: NsPasteboardPasteboardType) -> bool);
    optional_requirement!("textViewWritingToolsDidEnd(_:)" fn text_view_writing_tools_did_end(&self, main: MainThread, text_view: NsTextView));
    optional_requirement!("textView(_:writingToolsIgnoredRangesInEnclosingRange:)" fn text_view_writing_tools_ignored_ranges_in_enclosing_range(&self, main: MainThread, text_view: NsTextView, enclosing_range: NsRange) -> Vec<NsValue>);
    optional_requirement!("textViewWritingToolsWillBegin(_:)" fn text_view_writing_tools_will_begin(&self, main: MainThread, text_view: NsTextView));
    optional_requirement!("undoManager(for:)" fn undo_manager(&self, main: MainThread, view: NsTextView) -> Option<UndoManager>);
}

/// `AppKit.NSTextViewportLayoutController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTextViewportLayoutController")
)]
pub struct NsTextViewportLayoutController {
    pub(crate) absent: Absent,
}

impl Clone for NsTextViewportLayoutController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextViewportLayoutController {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextViewportLayoutController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextViewportLayoutController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextViewportLayoutController) -> bool {
        let _ = other;
        match self.absent {}
    }
}
