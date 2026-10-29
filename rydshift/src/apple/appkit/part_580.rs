// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAttributedStringKey {
    /// `Foundation.NSAttributedString.Key.accessibilityLanguage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityLanguage", module = "AppKit")
    )]
    pub fn accessibility_language(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilityCustomText`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityCustomText", module = "AppKit")
    )]
    pub fn accessibility_custom_text(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.accessibilityAnnotationTextAttribute`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "accessibilityAnnotationTextAttribute",
            module = "AppKit"
        )
    )]
    pub fn accessibility_annotation_text_attribute(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.writingToolsExclusion`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "writingToolsExclusion",
            available = "macOS 15.2",
            module = "AppKit"
        )
    )]
    pub fn writing_tools_exclusion(
        platform: Platform,
        since: SinceMacos15_2,
    ) -> NsAttributedStringKey {
        let _ = since;
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.cursor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "cursor", module = "AppKit")
    )]
    pub fn cursor(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.toolTip`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "toolTip", module = "AppKit")
    )]
    pub fn tool_tip(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.markedClauseSegment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "markedClauseSegment", module = "AppKit")
    )]
    pub fn marked_clause_segment(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.textAlternatives`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textAlternatives", module = "AppKit")
    )]
    pub fn text_alternatives(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.spellingState`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "spellingState", module = "AppKit")
    )]
    pub fn spelling_state(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }

    /// `Foundation.NSAttributedString.Key.superscript`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "superscript", module = "AppKit")
    )]
    pub fn superscript(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }
}

impl NsAttributedStringKey {
    /// `Foundation.NSAttributedString.Key.glyphInfo`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "glyphInfo", module = "AppKit")
    )]
    pub fn glyph_info(platform: Platform) -> NsAttributedStringKey {
        platform.never()
    }
}

impl NsCountedSet {
    /// `Foundation.NSCountedSet.init(collectionViewIndexPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(collectionViewIndexPath:)")
    )]
    pub fn with_collection_view_index_path(
        platform: Platform,
        index_path: &IndexPath,
    ) -> NsCountedSet {
        let _ = index_path;
        platform.never()
    }

    /// `Foundation.NSCountedSet.init(collectionViewIndexPaths:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(collectionViewIndexPaths:)")
    )]
    pub fn with_collection_view_index_paths(
        platform: Platform,
        index_paths: &[&IndexPath],
    ) -> NsCountedSet {
        let _ = index_paths;
        platform.never()
    }
}

impl NsExceptionName {
    /// `Foundation.NSExceptionName.printOperationExistsException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "printOperationExistsException", module = "AppKit")
    )]
    pub fn print_operation_exists_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.textLineTooLongException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textLineTooLongException", module = "AppKit")
    )]
    pub fn text_line_too_long_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.textNoSelectionException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textNoSelectionException", module = "AppKit")
    )]
    pub fn text_no_selection_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.wordTablesWriteException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "wordTablesWriteException", module = "AppKit")
    )]
    pub fn word_tables_write_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.wordTablesReadException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "wordTablesReadException", module = "AppKit")
    )]
    pub fn word_tables_read_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.textReadException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textReadException", module = "AppKit")
    )]
    pub fn text_read_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.textWriteException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textWriteException", module = "AppKit")
    )]
    pub fn text_write_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.pasteboardCommunicationException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "pasteboardCommunicationException",
            module = "AppKit"
        )
    )]
    pub fn pasteboard_communication_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.printingCommunicationException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "printingCommunicationException",
            module = "AppKit"
        )
    )]
    pub fn printing_communication_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.abortModalException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "abortModalException", module = "AppKit")
    )]
    pub fn abort_modal_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }
}
