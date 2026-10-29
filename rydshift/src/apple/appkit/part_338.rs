// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsResponder {
    /// `AppKit.NSResponder.deleteBackwardByDecomposingPreviousCharacter(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "deleteBackwardByDecomposingPreviousCharacter(_:)")
    )]
    pub fn delete_backward_by_decomposing_previous_character(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.deleteWordForward(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deleteWordForward(_:)"))]
    pub fn delete_word_forward(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.deleteWordBackward(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deleteWordBackward(_:)"))]
    pub fn delete_word_backward(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.deleteToBeginningOfLine(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deleteToBeginningOfLine(_:)"))]
    pub fn delete_to_beginning_of_line(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.deleteToEndOfLine(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deleteToEndOfLine(_:)"))]
    pub fn delete_to_end_of_line(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.deleteToBeginningOfParagraph(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "deleteToBeginningOfParagraph(_:)")
    )]
    pub fn delete_to_beginning_of_paragraph(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.deleteToEndOfParagraph(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deleteToEndOfParagraph(_:)"))]
    pub fn delete_to_end_of_paragraph(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.yank(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "yank(_:)"))]
    pub fn yank(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.complete(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "complete(_:)"))]
    pub fn complete(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.setMark(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setMark(_:)"))]
    pub fn set_mark(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}

impl NsResponder {
    /// `AppKit.NSResponder.deleteToMark(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deleteToMark(_:)"))]
    pub fn delete_to_mark(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.selectToMark(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectToMark(_:)"))]
    pub fn select_to_mark(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.swapWithMark(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "swapWithMark(_:)"))]
    pub fn swap_with_mark(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.cancelOperation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cancelOperation(_:)"))]
    pub fn cancel_operation(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.makeBaseWritingDirectionNatural(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBaseWritingDirectionNatural(_:)")
    )]
    pub fn make_base_writing_direction_natural(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.makeBaseWritingDirectionLeftToRight(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBaseWritingDirectionLeftToRight(_:)")
    )]
    pub fn make_base_writing_direction_left_to_right(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.makeBaseWritingDirectionRightToLeft(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBaseWritingDirectionRightToLeft(_:)")
    )]
    pub fn make_base_writing_direction_right_to_left(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.makeTextWritingDirectionNatural(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeTextWritingDirectionNatural(_:)")
    )]
    pub fn make_text_writing_direction_natural(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.makeTextWritingDirectionLeftToRight(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeTextWritingDirectionLeftToRight(_:)")
    )]
    pub fn make_text_writing_direction_left_to_right(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.makeTextWritingDirectionRightToLeft(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeTextWritingDirectionRightToLeft(_:)")
    )]
    pub fn make_text_writing_direction_right_to_left(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}

impl NsResponder {
    /// `AppKit.NSResponder.quickLookPreviewItems(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "quickLookPreviewItems(_:)"))]
    pub fn quick_look_preview_items(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.showContextMenuForSelection(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "showContextMenuForSelection(_:)")
    )]
    pub fn show_context_menu_for_selection(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSResponder.restoreUserActivityState(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "restoreUserActivityState(_:)")
    )]
    pub fn restore_user_activity_state(&self, user_activity: &NsUserActivity) {
        let _ = user_activity;
        match self.absent {}
    }

    /// `AppKit.NSResponder.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}
