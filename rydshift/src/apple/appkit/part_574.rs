// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsString {
    /// `Foundation.NSString.readableTypes(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "readableTypes(for:)", module = "AppKit")
    )]
    pub fn readable_types(
        platform: Platform,
        pasteboard: &NsPasteboard,
    ) -> Vec<NsPasteboardPasteboardType> {
        let _ = pasteboard;
        platform.never()
    }

    /// `Foundation.NSString.readingOptions(forType:pasteboard:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "readingOptions(forType:pasteboard:)",
            module = "AppKit"
        )
    )]
    pub fn reading_options(
        platform: Platform,
        type_: &NsPasteboardPasteboardType,
        pasteboard: &NsPasteboard,
    ) -> NsPasteboardReadingOptions {
        let _ = (type_, pasteboard);
        platform.never()
    }

    /// `Foundation.NSString.init(pasteboardPropertyList:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(pasteboardPropertyList:ofType:)", module = "AppKit")
    )]
    pub fn with_pasteboard_property_list_of_type(
        platform: Platform,
        property_list: &NsObject,
        type_: &NsPasteboardPasteboardType,
    ) -> Option<NsString> {
        let _ = (property_list, type_);
        platform.never()
    }

    /// `Foundation.NSString.writableTypes(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "writableTypes(for:)", module = "AppKit")
    )]
    pub fn writable_types(&self, pasteboard: &NsPasteboard) -> Vec<NsPasteboardPasteboardType> {
        let _ = pasteboard;
        match self.absent {}
    }

    /// `Foundation.NSString.writingOptions(forType:pasteboard:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "writingOptions(forType:pasteboard:)", module = "AppKit")
    )]
    pub fn writing_options(
        &self,
        type_: &NsPasteboardPasteboardType,
        pasteboard: &NsPasteboard,
    ) -> NsPasteboardWritingOptions {
        let _ = (type_, pasteboard);
        match self.absent {}
    }
}

impl Nsurl {
    /// `Foundation.NSURL.init(from:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(from:)", module = "AppKit")
    )]
    pub fn with_from(platform: Platform, paste_board: &NsPasteboard) -> Option<Nsurl> {
        let _ = paste_board;
        platform.never()
    }

    /// `Foundation.NSURL.write(to:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "write(to:)", module = "AppKit")
    )]
    pub fn write(&self, paste_board: &NsPasteboard) {
        let _ = paste_board;
        match self.absent {}
    }

    /// `Foundation.NSURL.readableTypes(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "readableTypes(for:)", module = "AppKit")
    )]
    pub fn readable_types(
        platform: Platform,
        pasteboard: &NsPasteboard,
    ) -> Vec<NsPasteboardPasteboardType> {
        let _ = pasteboard;
        platform.never()
    }

    /// `Foundation.NSURL.readingOptions(forType:pasteboard:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "readingOptions(forType:pasteboard:)",
            module = "AppKit"
        )
    )]
    pub fn reading_options(
        platform: Platform,
        type_: &NsPasteboardPasteboardType,
        pasteboard: &NsPasteboard,
    ) -> NsPasteboardReadingOptions {
        let _ = (type_, pasteboard);
        platform.never()
    }

    /// `Foundation.NSURL.init(pasteboardPropertyList:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(pasteboardPropertyList:ofType:)", module = "AppKit")
    )]
    pub fn with_pasteboard_property_list_of_type(
        platform: Platform,
        property_list: &NsObject,
        type_: &NsPasteboardPasteboardType,
    ) -> Option<Nsurl> {
        let _ = (property_list, type_);
        platform.never()
    }

    /// `Foundation.NSURL.writableTypes(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "writableTypes(for:)", module = "AppKit")
    )]
    pub fn writable_types(&self, pasteboard: &NsPasteboard) -> Vec<NsPasteboardPasteboardType> {
        let _ = pasteboard;
        match self.absent {}
    }

    /// `Foundation.NSURL.writingOptions(forType:pasteboard:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "writingOptions(forType:pasteboard:)", module = "AppKit")
    )]
    pub fn writing_options(
        &self,
        type_: &NsPasteboardPasteboardType,
        pasteboard: &NsPasteboard,
    ) -> NsPasteboardWritingOptions {
        let _ = (type_, pasteboard);
        match self.absent {}
    }
}

impl RunLoopMode {
    /// `Foundation.RunLoop.Mode.modalPanel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "modalPanel", module = "AppKit")
    )]
    pub fn modal_panel(platform: Platform) -> RunLoopMode {
        platform.never()
    }

    /// `Foundation.RunLoop.Mode.eventTracking`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "eventTracking", module = "AppKit")
    )]
    pub fn event_tracking(platform: Platform) -> RunLoopMode {
        platform.never()
    }
}

impl UrlResourceValues {
    /// `Foundation.URLResourceValues.labelColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "labelColor", module = "AppKit")
    )]
    pub fn label_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// `Foundation.URLResourceValues.customIcon`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "customIcon", module = "AppKit")
    )]
    pub fn custom_icon(&self) -> Option<NsImage> {
        match self.absent {}
    }
}
