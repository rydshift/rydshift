// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSegmentedControl {
    /// Sets `AppKit.NSSegmentedControl.trackingMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trackingMode", set))]
    pub fn set_tracking_mode(&self, value: NsSegmentedControlSwitchTracking) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.doubleValueForSelectedSegment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "doubleValueForSelectedSegment")
    )]
    pub fn double_value_for_selected_segment(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.selectedSegmentBezelColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedSegmentBezelColor"))]
    pub fn selected_segment_bezel_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSegmentedControl.selectedSegmentBezelColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selectedSegmentBezelColor", set)
    )]
    pub fn set_selected_segment_bezel_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.indexOfSelectedItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indexOfSelectedItem"))]
    pub fn index_of_selected_item(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.setAlignment(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAlignment(_:forSegment:)"))]
    pub fn set_alignment(&self, alignment: NsTextAlignment, segment: isize) {
        let _ = (alignment, segment);
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.alignment(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "alignment(forSegment:)"))]
    pub fn alignment(&self, segment: isize) -> NsTextAlignment {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.segmentDistribution`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "segmentDistribution"))]
    pub fn segment_distribution(&self) -> NsSegmentedControlDistribution {
        match self.absent {}
    }

    /// Sets `AppKit.NSSegmentedControl.segmentDistribution`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "segmentDistribution", set))]
    pub fn set_segment_distribution(&self, value: NsSegmentedControlDistribution) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.compress(withPrioritizedCompressionOptions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "compress(withPrioritizedCompressionOptions:)")
    )]
    pub fn compress(&self, prioritized_options: &[&NsUserInterfaceCompressionOptions]) {
        let _ = prioritized_options;
        match self.absent {}
    }
}

impl NsSegmentedControl {
    /// `AppKit.NSSegmentedControl.minimumSize(withPrioritizedCompressionOptions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "minimumSize(withPrioritizedCompressionOptions:)")
    )]
    pub fn minimum_size(
        &self,
        prioritized_options: &[&NsUserInterfaceCompressionOptions],
    ) -> CgSize {
        let _ = prioritized_options;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.activeCompressionOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "activeCompressionOptions"))]
    pub fn active_compression_options(&self) -> NsUserInterfaceCompressionOptions {
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsSegmentedControl {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSSegmentedControl.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsSegmentedControl> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSSegmentedControl.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsSegmentedControl {
        main.never()
    }
}

/// `AppKit.NSSegmentedControl.Distribution`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSSegmentedControl.Distribution")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsSegmentedControlDistribution {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fit"))]
    Fit,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fill"))]
    Fill,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fillEqually"))]
    FillEqually,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fillProportionally"))]
    FillProportionally,
}

/// `AppKit.NSSegmentedControl.Style`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSSegmentedControl.Style")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsSegmentedControlStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "rounded"))]
    Rounded,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "roundRect"))]
    RoundRect,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "texturedSquare"))]
    TexturedSquare,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "smallSquare"))]
    SmallSquare,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "separated"))]
    Separated,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "texturedRounded"))]
    TexturedRounded,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "capsule"))]
    Capsule,
}

/// `AppKit.NSSegmentedControl.SwitchTracking`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSSegmentedControl.SwitchTracking")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsSegmentedControlSwitchTracking {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "selectOne"))]
    SelectOne,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "selectAny"))]
    SelectAny,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "momentary"))]
    Momentary,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "momentaryAccelerator"))]
    MomentaryAccelerator,
}

/// `AppKit.NSSelectionAffinity`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSSelectionAffinity"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsSelectionAffinity {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "upstream"))]
    Upstream,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "downstream"))]
    Downstream,
}

/// `AppKit.NSSelectionGranularity`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSSelectionGranularity")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsSelectionGranularity {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "selectByCharacter"))]
    SelectByCharacter,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "selectByWord"))]
    SelectByWord,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "selectByParagraph"))]
    SelectByParagraph,
}
