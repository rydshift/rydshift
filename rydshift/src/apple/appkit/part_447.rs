// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextContainer {
    /// `AppKit.NSTextContainer.init(size:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(size:)"))]
    pub fn with_size(platform: Platform, size: CgSize) -> NsTextContainer {
        let _ = size;
        platform.never()
    }

    /// `AppKit.NSTextContainer.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> NsTextContainer {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSTextContainer.textLayoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textLayoutManager"))]
    pub fn text_layout_manager(&self) -> Option<NsTextLayoutManager> {
        match self.absent {}
    }

    /// `AppKit.NSTextContainer.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "size"))]
    pub fn size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextContainer.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "size", set))]
    pub fn set_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextContainer.lineBreakMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakMode"))]
    pub fn line_break_mode(&self) -> NsLineBreakMode {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextContainer.lineBreakMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakMode", set))]
    pub fn set_line_break_mode(&self, value: NsLineBreakMode) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextContainer.lineFragmentPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineFragmentPadding"))]
    pub fn line_fragment_padding(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextContainer.lineFragmentPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineFragmentPadding", set))]
    pub fn set_line_fragment_padding(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextContainer.maximumNumberOfLines`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumNumberOfLines"))]
    pub fn maximum_number_of_lines(&self) -> isize {
        match self.absent {}
    }
}

impl NsTextContainer {
    /// Sets `AppKit.NSTextContainer.maximumNumberOfLines`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumNumberOfLines", set))]
    pub fn set_maximum_number_of_lines(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextContainer.isSimpleRectangularTextContainer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isSimpleRectangularTextContainer")
    )]
    pub fn is_simple_rectangular_text_container(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSTextContainer.widthTracksTextView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "widthTracksTextView"))]
    pub fn width_tracks_text_view(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextContainer.widthTracksTextView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "widthTracksTextView", set))]
    pub fn set_width_tracks_text_view(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextContainer.heightTracksTextView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "heightTracksTextView"))]
    pub fn height_tracks_text_view(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextContainer.heightTracksTextView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "heightTracksTextView", set))]
    pub fn set_height_tracks_text_view(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextContainer.layoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutManager"))]
    pub fn layout_manager(&self) -> Option<NsLayoutManager> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextContainer.layoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutManager", set))]
    pub fn set_layout_manager(&self, value: Option<&NsLayoutManager>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextContainer.replaceLayoutManager(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replaceLayoutManager(_:)"))]
    pub fn replace_layout_manager(&self, new_layout_manager: &NsLayoutManager) {
        let _ = new_layout_manager;
        match self.absent {}
    }

    /// `AppKit.NSTextContainer.exclusionPaths`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "exclusionPaths"))]
    pub fn exclusion_paths(&self) -> Vec<NsBezierPath> {
        match self.absent {}
    }
}

impl NsTextContainer {
    /// Sets `AppKit.NSTextContainer.exclusionPaths`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "exclusionPaths", set))]
    pub fn set_exclusion_paths(&self, value: &[&NsBezierPath]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextContainer.textView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textView"))]
    pub fn text_view(&self) -> Option<NsTextView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextContainer.textView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textView", set))]
    pub fn set_text_view(&self, value: Option<&NsTextView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextContainer.init(containerSize:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(containerSize:)"))]
    pub fn with_container_size(platform: Platform, a_container_size: CgSize) -> NsTextContainer {
        let _ = a_container_size;
        platform.never()
    }

    /// `AppKit.NSTextContainer.containerSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "containerSize"))]
    pub fn container_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextContainer.containerSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "containerSize", set))]
    pub fn set_container_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextContainer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextContainer {
        platform.never()
    }

    /// `AppKit.NSTextContainer.layoutOrientation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutOrientation"))]
    pub fn layout_orientation(&self) -> NsLayoutManagerTextLayoutOrientation {
        match self.absent {}
    }

    /// `AppKit.NSTextContainer.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSTextContainer.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}
