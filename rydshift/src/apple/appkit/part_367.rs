// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSegmentedCell {
    /// `AppKit.NSSegmentedCell.width(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "width(forSegment:)"))]
    pub fn width(&self, segment: isize) -> f64 {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.setImage(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setImage(_:forSegment:)"))]
    pub fn set_image(&self, image: Option<&NsImage>, segment: isize) {
        let _ = (image, segment);
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.image(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "image(forSegment:)"))]
    pub fn image(&self, segment: isize) -> Option<NsImage> {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.setImageScaling(_:forSegment:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setImageScaling(_:forSegment:)")
    )]
    pub fn set_image_scaling(&self, scaling: NsImageScaling, segment: isize) {
        let _ = (scaling, segment);
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.imageScaling(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "imageScaling(forSegment:)"))]
    pub fn image_scaling(&self, segment: isize) -> NsImageScaling {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.setLabel(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setLabel(_:forSegment:)"))]
    pub fn set_label(&self, label: &str, segment: isize) {
        let _ = (label, segment);
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.label(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "label(forSegment:)"))]
    pub fn label(&self, segment: isize) -> Option<String> {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.setSelected(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setSelected(_:forSegment:)"))]
    pub fn set_selected(&self, selected: bool, segment: isize) {
        let _ = (selected, segment);
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.isSelected(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isSelected(forSegment:)"))]
    pub fn is_selected(&self, segment: isize) -> bool {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.setEnabled(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setEnabled(_:forSegment:)"))]
    pub fn set_enabled(&self, enabled: bool, segment: isize) {
        let _ = (enabled, segment);
        match self.absent {}
    }
}

impl NsSegmentedCell {
    /// `AppKit.NSSegmentedCell.isEnabled(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEnabled(forSegment:)"))]
    pub fn is_enabled(&self, segment: isize) -> bool {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.setMenu(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setMenu(_:forSegment:)"))]
    pub fn set_menu(&self, menu: Option<&NsMenu>, segment: isize) {
        let _ = (menu, segment);
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.menu(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "menu(forSegment:)"))]
    pub fn menu(&self, segment: isize) -> Option<NsMenu> {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.setToolTip(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setToolTip(_:forSegment:)"))]
    pub fn set_tool_tip(&self, tool_tip: Option<&str>, segment: isize) {
        let _ = (tool_tip, segment);
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.toolTip(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "toolTip(forSegment:)"))]
    pub fn tool_tip(&self, segment: isize) -> Option<String> {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.setTag(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setTag(_:forSegment:)"))]
    pub fn set_tag(&self, tag: isize, segment: isize) {
        let _ = (tag, segment);
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.tag(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tag(forSegment:)"))]
    pub fn tag(&self, segment: isize) -> isize {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.segmentStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "segmentStyle"))]
    pub fn segment_style(&self) -> NsSegmentedControlStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSSegmentedCell.segmentStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "segmentStyle", set))]
    pub fn set_segment_style(&self, value: NsSegmentedControlStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.drawSegment(_:inFrame:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "drawSegment(_:inFrame:with:)")
    )]
    pub fn draw_segment(&self, segment: isize, frame: CgRect, control_view: &NsView) {
        let _ = (segment, frame, control_view);
        match self.absent {}
    }
}

impl NsSegmentedCell {
    /// `AppKit.NSSegmentedCell.interiorBackgroundStyle(forSegment:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "interiorBackgroundStyle(forSegment:)")
    )]
    pub fn interior_background_style(&self, segment: isize) -> NsViewBackgroundStyle {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsSegmentedCell {
        main.never()
    }

    /// `AppKit.NSSegmentedCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsSegmentedCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSSegmentedCell.init(imageCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(imageCell:)"))]
    pub fn with_image_cell(main: MainThread, image: Option<&NsImage>) -> NsSegmentedCell {
        let _ = image;
        main.never()
    }

    /// `AppKit.NSSegmentedCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsSegmentedCell {
        let _ = coder;
        main.never()
    }
}
