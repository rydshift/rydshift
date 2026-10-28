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
    rydshift_tool::apple(raw = "AppKit.NSSegmentedControl.Distribution")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsSegmentedControlDistribution(pub isize);

impl NsSegmentedControlDistribution {
    /// `AppKit.NSSegmentedControl.Distribution.fit`.
    pub const FIT: NsSegmentedControlDistribution = NsSegmentedControlDistribution(0);

    /// `AppKit.NSSegmentedControl.Distribution.fill`.
    pub const FILL: NsSegmentedControlDistribution = NsSegmentedControlDistribution(1);

    /// `AppKit.NSSegmentedControl.Distribution.fillEqually`.
    pub const FILL_EQUALLY: NsSegmentedControlDistribution = NsSegmentedControlDistribution(2);

    /// `AppKit.NSSegmentedControl.Distribution.fillProportionally`.
    pub const FILL_PROPORTIONALLY: NsSegmentedControlDistribution =
        NsSegmentedControlDistribution(3);
}

/// `AppKit.NSSegmentedControl.Style`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSSegmentedControl.Style")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsSegmentedControlStyle(pub isize);

impl NsSegmentedControlStyle {
    /// `AppKit.NSSegmentedControl.Style.automatic`.
    pub const AUTOMATIC: NsSegmentedControlStyle = NsSegmentedControlStyle(0);

    /// `AppKit.NSSegmentedControl.Style.rounded`.
    pub const ROUNDED: NsSegmentedControlStyle = NsSegmentedControlStyle(1);

    /// `AppKit.NSSegmentedControl.Style.roundRect`.
    pub const ROUND_RECT: NsSegmentedControlStyle = NsSegmentedControlStyle(3);

    /// `AppKit.NSSegmentedControl.Style.texturedSquare`.
    pub const TEXTURED_SQUARE: NsSegmentedControlStyle = NsSegmentedControlStyle(4);

    /// `AppKit.NSSegmentedControl.Style.smallSquare`.
    pub const SMALL_SQUARE: NsSegmentedControlStyle = NsSegmentedControlStyle(6);

    /// `AppKit.NSSegmentedControl.Style.separated`.
    pub const SEPARATED: NsSegmentedControlStyle = NsSegmentedControlStyle(8);

    /// `AppKit.NSSegmentedControl.Style.texturedRounded`.
    pub const TEXTURED_ROUNDED: NsSegmentedControlStyle = NsSegmentedControlStyle(2);

    /// `AppKit.NSSegmentedControl.Style.capsule`.
    pub const CAPSULE: NsSegmentedControlStyle = NsSegmentedControlStyle(5);
}

/// `AppKit.NSSegmentedControl.SwitchTracking`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSSegmentedControl.SwitchTracking")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsSegmentedControlSwitchTracking(pub usize);

impl NsSegmentedControlSwitchTracking {
    /// `AppKit.NSSegmentedControl.SwitchTracking.selectOne`.
    pub const SELECT_ONE: NsSegmentedControlSwitchTracking = NsSegmentedControlSwitchTracking(0);

    /// `AppKit.NSSegmentedControl.SwitchTracking.selectAny`.
    pub const SELECT_ANY: NsSegmentedControlSwitchTracking = NsSegmentedControlSwitchTracking(1);

    /// `AppKit.NSSegmentedControl.SwitchTracking.momentary`.
    pub const MOMENTARY: NsSegmentedControlSwitchTracking = NsSegmentedControlSwitchTracking(2);

    /// `AppKit.NSSegmentedControl.SwitchTracking.momentaryAccelerator`.
    pub const MOMENTARY_ACCELERATOR: NsSegmentedControlSwitchTracking =
        NsSegmentedControlSwitchTracking(3);
}

/// `any AppKit.NSSeguePerforming`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSSeguePerforming"))]
pub struct AnyNsSeguePerforming {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsSeguePerforming {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsSeguePerforming {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsSeguePerforming) -> bool {
        let _ = other;
        match self.absent {}
    }
}
