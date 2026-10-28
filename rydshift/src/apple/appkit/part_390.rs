// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTableView {
    /// `AppKit.NSTableView.ignoreModifierKeys(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "ignoreModifierKeys(for:)"))]
    pub fn ignore_modifier_keys(&self, session: &NsDraggingSession) -> bool {
        let _ = session;
        match self.absent {}
    }

    /// `AppKit.NSTableView.textShouldBeginEditing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textShouldBeginEditing(_:)"))]
    pub fn text_should_begin_editing(&self, text_object: &NsText) -> bool {
        let _ = text_object;
        match self.absent {}
    }

    /// `AppKit.NSTableView.textShouldEndEditing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textShouldEndEditing(_:)"))]
    pub fn text_should_end_editing(&self, text_object: &NsText) -> bool {
        let _ = text_object;
        match self.absent {}
    }

    /// `AppKit.NSTableView.textDidBeginEditing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textDidBeginEditing(_:)"))]
    pub fn text_did_begin_editing(&self, notification: &Notification) {
        let _ = notification;
        match self.absent {}
    }

    /// `AppKit.NSTableView.textDidEndEditing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textDidEndEditing(_:)"))]
    pub fn text_did_end_editing(&self, notification: &Notification) {
        let _ = notification;
        match self.absent {}
    }

    /// `AppKit.NSTableView.textDidChange(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textDidChange(_:)"))]
    pub fn text_did_change(&self, notification: &Notification) {
        let _ = notification;
        match self.absent {}
    }

    /// `AppKit.NSTableView.textView(_:clickedOnLink:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textView(_:clickedOnLink:at:)")
    )]
    pub fn text_view_clicked_on_link_at(
        &self,
        text_view: &NsTextView,
        link: &NsObject,
        char_index: isize,
    ) -> bool {
        let _ = (text_view, link, char_index);
        match self.absent {}
    }

    /// `AppKit.NSTableView.textView(_:willChangeSelectionFromCharacterRange:toCharacterRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "textView(_:willChangeSelectionFromCharacterRange:toCharacterRange:)"
        )
    )]
    pub fn text_view_will_change_selection_from_character_range_to_character_range(
        &self,
        text_view: &NsTextView,
        old_selected_char_range: NsRange,
        new_selected_char_range: NsRange,
    ) -> NsRange {
        let _ = (text_view, old_selected_char_range, new_selected_char_range);
        match self.absent {}
    }

    /// `AppKit.NSTableView.textView(_:willChangeSelectionFromCharacterRanges:toCharacterRanges:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "textView(_:willChangeSelectionFromCharacterRanges:toCharacterRanges:)"
        )
    )]
    pub fn text_view_will_change_selection_from_character_ranges_to_character_ranges(
        &self,
        text_view: &NsTextView,
        old_selected_char_ranges: &[&NsValue],
        new_selected_char_ranges: &[&NsValue],
    ) -> Vec<NsValue> {
        let _ = (
            text_view,
            old_selected_char_ranges,
            new_selected_char_ranges,
        );
        match self.absent {}
    }

    /// `AppKit.NSTableView.textView(_:shouldChangeTextInRanges:replacementStrings:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textView(_:shouldChangeTextInRanges:replacementStrings:)")
    )]
    pub fn text_view_should_change_text_in_ranges_replacement_strings(
        &self,
        text_view: &NsTextView,
        affected_ranges: &[&NsValue],
        replacement_strings: Option<&[&str]>,
    ) -> bool {
        let _ = (text_view, affected_ranges, replacement_strings);
        match self.absent {}
    }
}

impl NsTableView {
    /// `AppKit.NSTableView.textViewDidChangeSelection(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textViewDidChangeSelection(_:)")
    )]
    pub fn text_view_did_change_selection(&self, notification: &Notification) {
        let _ = notification;
        match self.absent {}
    }

    /// `AppKit.NSTableView.textViewDidChangeTypingAttributes(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textViewDidChangeTypingAttributes(_:)")
    )]
    pub fn text_view_did_change_typing_attributes(&self, notification: &Notification) {
        let _ = notification;
        match self.absent {}
    }

    /// `AppKit.NSTableView.textView(_:willDisplayToolTip:forCharacterAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textView(_:willDisplayToolTip:forCharacterAt:)")
    )]
    pub fn text_view_will_display_tool_tip_for_character_at(
        &self,
        text_view: &NsTextView,
        tooltip: &str,
        character_index: isize,
    ) -> Option<String> {
        let _ = (text_view, tooltip, character_index);
        match self.absent {}
    }

    /// `AppKit.NSTableView.textView(_:shouldChangeTextIn:replacementString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textView(_:shouldChangeTextIn:replacementString:)")
    )]
    pub fn text_view_should_change_text_in_replacement_string(
        &self,
        text_view: &NsTextView,
        affected_char_range: NsRange,
        replacement_string: Option<&str>,
    ) -> bool {
        let _ = (text_view, affected_char_range, replacement_string);
        match self.absent {}
    }

    /// `AppKit.NSTableView.textView(_:shouldSetSpellingState:range:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textView(_:shouldSetSpellingState:range:)")
    )]
    pub fn text_view_should_set_spelling_state_range(
        &self,
        text_view: &NsTextView,
        value: isize,
        affected_char_range: NsRange,
    ) -> isize {
        let _ = (text_view, value, affected_char_range);
        match self.absent {}
    }

    /// `AppKit.NSTableView.textView(_:menu:for:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textView(_:menu:for:at:)"))]
    pub fn text_view_menu_for_at(
        &self,
        view: &NsTextView,
        menu: &NsMenu,
        event: &NsEvent,
        char_index: isize,
    ) -> Option<NsMenu> {
        let _ = (view, menu, event, char_index);
        match self.absent {}
    }

    /// `AppKit.NSTableView.textView(_:urlForContentsOf:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textView(_:urlForContentsOf:at:)")
    )]
    pub fn text_view_url_for_contents_of_at(
        &self,
        text_view: &NsTextView,
        text_attachment: &NsTextAttachment,
        char_index: isize,
    ) -> Option<Url> {
        let _ = (text_view, text_attachment, char_index);
        match self.absent {}
    }

    /// `AppKit.NSTableView.textView(_:willShow:forItems:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textView(_:willShow:forItems:)")
    )]
    pub fn text_view_will_show_for_items(
        &self,
        text_view: &NsTextView,
        service_picker: &NsSharingServicePicker,
        items: &[&NsObject],
    ) -> Option<NsSharingServicePicker> {
        let _ = (text_view, service_picker, items);
        match self.absent {}
    }

    /// `AppKit.NSTableView.undoManager(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "undoManager(for:)"))]
    pub fn undo_manager(&self, view: &NsTextView) -> Option<UndoManager> {
        let _ = view;
        match self.absent {}
    }

    /// `AppKit.NSTableView.textView(_:shouldUpdateTouchBarItemIdentifiers:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textView(_:shouldUpdateTouchBarItemIdentifiers:)")
    )]
    pub fn text_view_should_update_touch_bar_item_identifiers(
        &self,
        text_view: &NsTextView,
        identifiers: &[&NsTouchBarItemIdentifier],
    ) -> Vec<NsTouchBarItemIdentifier> {
        let _ = (text_view, identifiers);
        match self.absent {}
    }
}
