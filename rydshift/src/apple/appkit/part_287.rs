// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPasteboardName {
    /// `AppKit.NSPasteboard.Name.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsPasteboardName {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSPasteboard.Name.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsPasteboardName {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSPasteboard.Name.general`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "general"))]
    pub fn general(platform: Platform) -> NsPasteboardName {
        platform.never()
    }

    /// `AppKit.NSPasteboard.Name.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "font"))]
    pub fn font(platform: Platform) -> NsPasteboardName {
        platform.never()
    }

    /// `AppKit.NSPasteboard.Name.ruler`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ruler"))]
    pub fn ruler(platform: Platform) -> NsPasteboardName {
        platform.never()
    }

    /// `AppKit.NSPasteboard.Name.find`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "find"))]
    pub fn find(platform: Platform) -> NsPasteboardName {
        platform.never()
    }

    /// `AppKit.NSPasteboard.Name.drag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "drag"))]
    pub fn drag(platform: Platform) -> NsPasteboardName {
        platform.never()
    }
}

/// `AppKit.NSPasteboard.PasteboardType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSPasteboard.PasteboardType")
)]
pub struct NsPasteboardPasteboardType {
    pub(crate) absent: Absent,
}

impl Clone for NsPasteboardPasteboardType {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPasteboardPasteboardType {
    /// `AppKit.NSPasteboard.PasteboardType.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsPasteboardPasteboardType {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSPasteboard.PasteboardType.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsPasteboardPasteboardType {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSPasteboard.PasteboardType.string`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "string"))]
    pub fn string(platform: Platform) -> NsPasteboardPasteboardType {
        platform.never()
    }

    /// `AppKit.NSPasteboard.PasteboardType.pdf`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pdf"))]
    pub fn pdf(platform: Platform) -> NsPasteboardPasteboardType {
        platform.never()
    }

    /// `AppKit.NSPasteboard.PasteboardType.tiff`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tiff"))]
    pub fn tiff(platform: Platform) -> NsPasteboardPasteboardType {
        platform.never()
    }

    /// `AppKit.NSPasteboard.PasteboardType.png`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "png"))]
    pub fn png(platform: Platform) -> NsPasteboardPasteboardType {
        platform.never()
    }

    /// `AppKit.NSPasteboard.PasteboardType.rtf`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rtf"))]
    pub fn rtf(platform: Platform) -> NsPasteboardPasteboardType {
        platform.never()
    }

    /// `AppKit.NSPasteboard.PasteboardType.rtfd`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rtfd"))]
    pub fn rtfd(platform: Platform) -> NsPasteboardPasteboardType {
        platform.never()
    }

    /// `AppKit.NSPasteboard.PasteboardType.html`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "html"))]
    pub fn html(platform: Platform) -> NsPasteboardPasteboardType {
        platform.never()
    }

    /// `AppKit.NSPasteboard.PasteboardType.tabularText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tabularText"))]
    pub fn tabular_text(platform: Platform) -> NsPasteboardPasteboardType {
        platform.never()
    }
}

impl NsPasteboardPasteboardType {
    /// `AppKit.NSPasteboard.PasteboardType.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "font"))]
    pub fn font(platform: Platform) -> NsPasteboardPasteboardType {
        platform.never()
    }

    /// `AppKit.NSPasteboard.PasteboardType.ruler`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ruler"))]
    pub fn ruler(platform: Platform) -> NsPasteboardPasteboardType {
        platform.never()
    }

    /// `AppKit.NSPasteboard.PasteboardType.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "color"))]
    pub fn color(platform: Platform) -> NsPasteboardPasteboardType {
        platform.never()
    }

    /// `AppKit.NSPasteboard.PasteboardType.sound`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sound"))]
    pub fn sound(platform: Platform) -> NsPasteboardPasteboardType {
        platform.never()
    }

    /// `AppKit.NSPasteboard.PasteboardType.multipleTextSelection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "multipleTextSelection")
    )]
    pub fn multiple_text_selection(platform: Platform) -> NsPasteboardPasteboardType {
        platform.never()
    }

    /// `AppKit.NSPasteboard.PasteboardType.textFinderOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "textFinderOptions"))]
    pub fn text_finder_options(platform: Platform) -> NsPasteboardPasteboardType {
        platform.never()
    }

    /// `AppKit.NSPasteboard.PasteboardType.URL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "URL"))]
    pub fn url(platform: Platform) -> NsPasteboardPasteboardType {
        platform.never()
    }

    /// `AppKit.NSPasteboard.PasteboardType.fileURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fileURL"))]
    pub fn file_url(platform: Platform) -> NsPasteboardPasteboardType {
        platform.never()
    }

    /// `AppKit.NSPasteboard.PasteboardType.fileContents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fileContents"))]
    pub fn file_contents(platform: Platform) -> NsPasteboardPasteboardType {
        platform.never()
    }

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
}
