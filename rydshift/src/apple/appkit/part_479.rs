// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextView {
    /// `AppKit.NSTextView.stronglyReferencesTextStorage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "stronglyReferencesTextStorage")
    )]
    pub fn strongly_references_text_storage(main: MainThread) -> bool {
        main.never()
    }

    /// `AppKit.NSTextView.performValidatedReplacement(in:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "performValidatedReplacement(in:with:)")
    )]
    pub fn perform_validated_replacement(
        &self,
        range: NsRange,
        attributed_string: &NsAttributedString,
    ) -> bool {
        let _ = (range, attributed_string);
        match self.absent {}
    }

    /// `AppKit.NSTextView.usesAdaptiveColorMappingForDarkAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "usesAdaptiveColorMappingForDarkAppearance")
    )]
    pub fn uses_adaptive_color_mapping_for_dark_appearance(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.usesAdaptiveColorMappingForDarkAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "usesAdaptiveColorMappingForDarkAppearance", set)
    )]
    pub fn set_uses_adaptive_color_mapping_for_dark_appearance(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.complete(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "complete(_:)"))]
    pub fn complete(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.rangeForUserCompletion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rangeForUserCompletion"))]
    pub fn range_for_user_completion(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSTextView.insertCompletion(_:forPartialWordRange:movement:isFinal:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertCompletion(_:forPartialWordRange:movement:isFinal:)")
    )]
    pub fn insert_completion(&self, word: &str, char_range: NsRange, movement: isize, flag: bool) {
        let _ = (word, char_range, movement, flag);
        match self.absent {}
    }

    /// `AppKit.NSTextView.writablePasteboardTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "writablePasteboardTypes"))]
    pub fn writable_pasteboard_types(&self) -> Vec<NsPasteboardPasteboardType> {
        match self.absent {}
    }

    /// `AppKit.NSTextView.writeSelection(to:type:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "writeSelection(to:type:)"))]
    pub fn write_selection_to_type(
        &self,
        pboard: &NsPasteboard,
        type_: &NsPasteboardPasteboardType,
    ) -> bool {
        let _ = (pboard, type_);
        match self.absent {}
    }

    /// `AppKit.NSTextView.writeSelection(to:types:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "writeSelection(to:types:)"))]
    pub fn write_selection_to_types(
        &self,
        pboard: &NsPasteboard,
        types: &[&NsPasteboardPasteboardType],
    ) -> bool {
        let _ = (pboard, types);
        match self.absent {}
    }
}

impl NsTextView {
    /// `AppKit.NSTextView.readablePasteboardTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "readablePasteboardTypes"))]
    pub fn readable_pasteboard_types(&self) -> Vec<NsPasteboardPasteboardType> {
        match self.absent {}
    }

    /// `AppKit.NSTextView.preferredPasteboardType(from:restrictedToTypesFrom:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "preferredPasteboardType(from:restrictedToTypesFrom:)")
    )]
    pub fn preferred_pasteboard_type(
        &self,
        available_types: &[&NsPasteboardPasteboardType],
        allowed_types: Option<&[&NsPasteboardPasteboardType]>,
    ) -> Option<NsPasteboardPasteboardType> {
        let _ = (available_types, allowed_types);
        match self.absent {}
    }

    /// `AppKit.NSTextView.readSelection(from:type:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "readSelection(from:type:)"))]
    pub fn read_selection_from_type(
        &self,
        pboard: &NsPasteboard,
        type_: &NsPasteboardPasteboardType,
    ) -> bool {
        let _ = (pboard, type_);
        match self.absent {}
    }

    /// `AppKit.NSTextView.readSelection(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "readSelection(from:)"))]
    pub fn read_selection_from(&self, pboard: &NsPasteboard) -> bool {
        let _ = pboard;
        match self.absent {}
    }

    /// `AppKit.NSTextView.registerForServices()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "registerForServices()")
    )]
    pub fn register_for_services(main: MainThread) {
        main.never()
    }

    /// `AppKit.NSTextView.pasteAsPlainText(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "pasteAsPlainText(_:)"))]
    pub fn paste_as_plain_text(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.pasteAsRichText(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "pasteAsRichText(_:)"))]
    pub fn paste_as_rich_text(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.dragSelection(with:offset:slideBack:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dragSelection(with:offset:slideBack:)")
    )]
    pub fn drag_selection(&self, event: &NsEvent, mouse_offset: CgSize, slide_back: bool) -> bool {
        let _ = (event, mouse_offset, slide_back);
        match self.absent {}
    }

    /// `AppKit.NSTextView.acceptableDragTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "acceptableDragTypes"))]
    pub fn acceptable_drag_types(&self) -> Vec<NsPasteboardPasteboardType> {
        match self.absent {}
    }

    /// `AppKit.NSTextView.dragOperation(for:type:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dragOperation(for:type:)"))]
    pub fn drag_operation(
        &self,
        drag_info: &AnyNsDraggingInfo,
        type_: &NsPasteboardPasteboardType,
    ) -> NsDragOperation {
        let _ = (drag_info, type_);
        match self.absent {}
    }
}
