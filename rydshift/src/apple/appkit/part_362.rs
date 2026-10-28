// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSegmentedControl {
    /// `AppKit.NSSegmentedControl.segmentCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "segmentCount"))]
    pub fn segment_count(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSSegmentedControl.segmentCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "segmentCount", set))]
    pub fn set_segment_count(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.selectedSegment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedSegment"))]
    pub fn selected_segment(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSSegmentedControl.selectedSegment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedSegment", set))]
    pub fn set_selected_segment(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.selectSegment(withTag:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectSegment(withTag:)"))]
    pub fn select_segment(&self, tag: isize) -> bool {
        let _ = tag;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.setWidth(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setWidth(_:forSegment:)"))]
    pub fn set_width(&self, width: f64, segment: isize) {
        let _ = (width, segment);
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.width(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "width(forSegment:)"))]
    pub fn width(&self, segment: isize) -> f64 {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.setImage(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setImage(_:forSegment:)"))]
    pub fn set_image(&self, image: Option<&NsImage>, segment: isize) {
        let _ = (image, segment);
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.image(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "image(forSegment:)"))]
    pub fn image(&self, segment: isize) -> Option<NsImage> {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.setImageScaling(_:forSegment:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setImageScaling(_:forSegment:)")
    )]
    pub fn set_image_scaling(&self, scaling: NsImageScaling, segment: isize) {
        let _ = (scaling, segment);
        match self.absent {}
    }
}

impl NsSegmentedControl {
    /// `AppKit.NSSegmentedControl.imageScaling(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "imageScaling(forSegment:)"))]
    pub fn image_scaling(&self, segment: isize) -> NsImageScaling {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.setLabel(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setLabel(_:forSegment:)"))]
    pub fn set_label(&self, label: &str, segment: isize) {
        let _ = (label, segment);
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.label(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "label(forSegment:)"))]
    pub fn label(&self, segment: isize) -> Option<String> {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.setMenu(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setMenu(_:forSegment:)"))]
    pub fn set_menu(&self, menu: Option<&NsMenu>, segment: isize) {
        let _ = (menu, segment);
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.menu(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "menu(forSegment:)"))]
    pub fn menu(&self, segment: isize) -> Option<NsMenu> {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.setSelected(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setSelected(_:forSegment:)"))]
    pub fn set_selected(&self, selected: bool, segment: isize) {
        let _ = (selected, segment);
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.isSelected(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isSelected(forSegment:)"))]
    pub fn is_selected(&self, segment: isize) -> bool {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.setEnabled(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setEnabled(_:forSegment:)"))]
    pub fn set_enabled(&self, enabled: bool, segment: isize) {
        let _ = (enabled, segment);
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.isEnabled(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEnabled(forSegment:)"))]
    pub fn is_enabled(&self, segment: isize) -> bool {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.setToolTip(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setToolTip(_:forSegment:)"))]
    pub fn set_tool_tip(&self, tool_tip: Option<&str>, segment: isize) {
        let _ = (tool_tip, segment);
        match self.absent {}
    }
}

impl NsSegmentedControl {
    /// `AppKit.NSSegmentedControl.toolTip(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "toolTip(forSegment:)"))]
    pub fn tool_tip(&self, segment: isize) -> Option<String> {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.setTag(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setTag(_:forSegment:)"))]
    pub fn set_tag(&self, tag: isize, segment: isize) {
        let _ = (tag, segment);
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.tag(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tag(forSegment:)"))]
    pub fn tag(&self, segment: isize) -> isize {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.setShowsMenuIndicator(_:forSegment:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setShowsMenuIndicator(_:forSegment:)")
    )]
    pub fn set_shows_menu_indicator(&self, shows_menu_indicator: bool, segment: isize) {
        let _ = (shows_menu_indicator, segment);
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.showsMenuIndicator(forSegment:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "showsMenuIndicator(forSegment:)")
    )]
    pub fn shows_menu_indicator(&self, segment: isize) -> bool {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.segmentStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "segmentStyle"))]
    pub fn segment_style(&self) -> NsSegmentedControlStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSSegmentedControl.segmentStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "segmentStyle", set))]
    pub fn set_segment_style(&self, value: NsSegmentedControlStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded"))]
    pub fn is_spring_loaded(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSegmentedControl.isSpringLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSpringLoaded", set))]
    pub fn set_is_spring_loaded(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.trackingMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trackingMode"))]
    pub fn tracking_mode(&self) -> NsSegmentedControlSwitchTracking {
        match self.absent {}
    }
}
