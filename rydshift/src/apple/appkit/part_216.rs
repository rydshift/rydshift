// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPasteboardPasteboardType {
    /// `AppKit.NSPasteboard.PasteboardType.fileNameType(forPathExtension:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "fileNameType(forPathExtension:)")
    )]
    pub fn file_name_type(
        platform: Platform,
        file_type: &str,
    ) -> Option<NsPasteboardPasteboardType> {
        let _ = file_type;
        platform.never()
    }

    /// `AppKit.NSPasteboard.PasteboardType.fileContentsType(forPathExtension:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "fileContentsType(forPathExtension:)")
    )]
    pub fn file_contents_type(
        platform: Platform,
        file_type: &str,
    ) -> Option<NsPasteboardPasteboardType> {
        let _ = file_type;
        platform.never()
    }

    /// `AppKit.NSPasteboard.PasteboardType.representedPathExtension`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "representedPathExtension"))]
    pub fn represented_path_extension(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.PasteboardType.representedPathExtensions(from:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "representedPathExtensions(from:)")
    )]
    pub fn represented_path_extensions(
        platform: Platform,
        pboard_types: &[&NsPasteboardPasteboardType],
    ) -> Option<Vec<String>> {
        let _ = pboard_types;
        platform.never()
    }
}

/// `AppKit.NSPasteboard.PasteboardType.FindPanelSearchOptionKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "AppKit.NSPasteboard.PasteboardType.FindPanelSearchOptionKey"
    )
)]
pub struct NsPasteboardPasteboardTypeFindPanelSearchOptionKey {
    pub(crate) absent: Absent,
}

impl Clone for NsPasteboardPasteboardTypeFindPanelSearchOptionKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPasteboardPasteboardTypeFindPanelSearchOptionKey {
    /// `AppKit.NSPasteboard.PasteboardType.FindPanelSearchOptionKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsPasteboardPasteboardTypeFindPanelSearchOptionKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSPasteboard.PasteboardType.FindPanelSearchOptionKey.findPanelCaseInsensitiveSearch`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "findPanelCaseInsensitiveSearch")
    )]
    pub fn find_panel_case_insensitive_search(
        platform: Platform,
    ) -> NsPasteboardPasteboardTypeFindPanelSearchOptionKey {
        platform.never()
    }

    /// `AppKit.NSPasteboard.PasteboardType.FindPanelSearchOptionKey.findPanelSubstringMatch`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "findPanelSubstringMatch")
    )]
    pub fn find_panel_substring_match(
        platform: Platform,
    ) -> NsPasteboardPasteboardTypeFindPanelSearchOptionKey {
        platform.never()
    }
}

/// `AppKit.NSPasteboard.PasteboardType.TextFinderOptionKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSPasteboard.PasteboardType.TextFinderOptionKey")
)]
pub struct NsPasteboardPasteboardTypeTextFinderOptionKey {
    pub(crate) absent: Absent,
}

impl Clone for NsPasteboardPasteboardTypeTextFinderOptionKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPasteboardPasteboardTypeTextFinderOptionKey {
    /// `AppKit.NSPasteboard.PasteboardType.TextFinderOptionKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsPasteboardPasteboardTypeTextFinderOptionKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSPasteboard.PasteboardType.TextFinderOptionKey.textFinderCaseInsensitiveKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textFinderCaseInsensitiveKey")
    )]
    pub fn text_finder_case_insensitive_key(
        platform: Platform,
    ) -> NsPasteboardPasteboardTypeTextFinderOptionKey {
        platform.never()
    }

    /// `AppKit.NSPasteboard.PasteboardType.TextFinderOptionKey.textFinderMatchingTypeKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textFinderMatchingTypeKey")
    )]
    pub fn text_finder_matching_type_key(
        platform: Platform,
    ) -> NsPasteboardPasteboardTypeTextFinderOptionKey {
        platform.never()
    }
}

/// `AppKit.NSPasteboard.ReadingOptionKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSPasteboard.ReadingOptionKey")
)]
pub struct NsPasteboardReadingOptionKey {
    pub(crate) absent: Absent,
}

impl Clone for NsPasteboardReadingOptionKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPasteboardReadingOptionKey {
    /// `AppKit.NSPasteboard.ReadingOptionKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsPasteboardReadingOptionKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSPasteboard.ReadingOptionKey.urlReadingFileURLsOnly`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "urlReadingFileURLsOnly")
    )]
    pub fn url_reading_file_ur_ls_only(platform: Platform) -> NsPasteboardReadingOptionKey {
        platform.never()
    }

    /// `AppKit.NSPasteboard.ReadingOptionKey.urlReadingContentsConformToTypes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "urlReadingContentsConformToTypes")
    )]
    pub fn url_reading_contents_conform_to_types(
        platform: Platform,
    ) -> NsPasteboardReadingOptionKey {
        platform.never()
    }
}

/// `AppKit.NSPasteboard.ReadingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSPasteboard.ReadingOptions")
)]
pub struct NsPasteboardReadingOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsPasteboardReadingOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPasteboardReadingOptions {
    /// `AppKit.NSPasteboard.ReadingOptions.asData`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "asData"))]
    pub fn as_data(platform: Platform) -> NsPasteboardReadingOptions {
        platform.never()
    }

    /// `AppKit.NSPasteboard.ReadingOptions.asString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "asString"))]
    pub fn as_string(platform: Platform) -> NsPasteboardReadingOptions {
        platform.never()
    }

    /// `AppKit.NSPasteboard.ReadingOptions.asPropertyList`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "asPropertyList"))]
    pub fn as_property_list(platform: Platform) -> NsPasteboardReadingOptions {
        platform.never()
    }

    /// `AppKit.NSPasteboard.ReadingOptions.asKeyedArchive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "asKeyedArchive"))]
    pub fn as_keyed_archive(platform: Platform) -> NsPasteboardReadingOptions {
        platform.never()
    }
}
