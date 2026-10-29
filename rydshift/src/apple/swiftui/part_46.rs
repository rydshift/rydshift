// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl FileDialogBrowserOptions {
    /// `SwiftUI.FileDialogBrowserOptions.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.FileDialogBrowserOptions.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> FileDialogBrowserOptions {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.FileDialogBrowserOptions.enumeratePackages`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "enumeratePackages"))]
    pub fn enumerate_packages(platform: Platform) -> FileDialogBrowserOptions {
        platform.never()
    }

    /// `SwiftUI.FileDialogBrowserOptions.includeHiddenFiles`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "includeHiddenFiles"))]
    pub fn include_hidden_files(platform: Platform) -> FileDialogBrowserOptions {
        platform.never()
    }

    /// `SwiftUI.FileDialogBrowserOptions.displayFileExtensions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "displayFileExtensions")
    )]
    pub fn display_file_extensions(platform: Platform) -> FileDialogBrowserOptions {
        platform.never()
    }
}

/// `SwiftUI.FileDocumentReadConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.FileDocumentReadConfiguration")
)]
pub struct FileDocumentReadConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for FileDocumentReadConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl FileDocumentReadConfiguration {
    /// `SwiftUI.FileDocumentReadConfiguration.file`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "file"))]
    pub fn file(&self) -> FileWrapper {
        match self.absent {}
    }
}

/// `SwiftUI.FileDocumentWriteConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.FileDocumentWriteConfiguration")
)]
pub struct FileDocumentWriteConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for FileDocumentWriteConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl FileDocumentWriteConfiguration {
    /// `SwiftUI.FileDocumentWriteConfiguration.existingFile`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "existingFile"))]
    pub fn existing_file(&self) -> Option<FileWrapper> {
        match self.absent {}
    }
}

/// `SwiftUI.FillShapeStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.FillShapeStyle"))]
pub struct FillShapeStyle {
    pub(crate) absent: Absent,
}

impl Clone for FillShapeStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl FillShapeStyle {
    /// `SwiftUI.FillShapeStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> FillShapeStyle {
        platform.never()
    }
}

/// `SwiftUI.FillStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.FillStyle"))]
pub struct FillStyle {
    pub(crate) absent: Absent,
}

impl Clone for FillStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl FillStyle {
    /// `SwiftUI.FillStyle.isEOFilled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEOFilled"))]
    pub fn is_eo_filled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUI.FillStyle.isEOFilled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEOFilled", set))]
    pub fn set_is_eo_filled(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.FillStyle.isAntialiased`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isAntialiased"))]
    pub fn is_antialiased(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUI.FillStyle.isAntialiased`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isAntialiased", set))]
    pub fn set_is_antialiased(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.FillStyle.init(eoFill:antialiased:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(eoFill:antialiased:)"))]
    pub fn with_eo_fill_antialiased(
        platform: Platform,
        eo_fill: bool,
        antialiased: bool,
    ) -> FillStyle {
        let _ = (eo_fill, antialiased);
        platform.never()
    }
}

/// `SwiftUI.FittedPresentationSizing`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.FittedPresentationSizing")
)]
pub struct FittedPresentationSizing {
    pub(crate) absent: Absent,
}

impl Clone for FittedPresentationSizing {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl FittedPresentationSizing {
    /// `SwiftUI.FittedPresentationSizing.proposedSize(for:context:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "proposedSize(for:context:)"))]
    pub fn proposed_size(
        &self,
        root: &PresentationSizingRoot,
        context: &PresentationSizingContext,
    ) -> ProposedViewSize {
        let _ = (root, context);
        match self.absent {}
    }
}

/// `SwiftUI.FixedTextVariant`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.FixedTextVariant"))]
pub struct FixedTextVariant {
    pub(crate) absent: Absent,
}

impl Clone for FixedTextVariant {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.FocusInteractions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.FocusInteractions")
)]
pub struct FocusInteractions {
    pub(crate) absent: Absent,
}

impl Clone for FocusInteractions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
