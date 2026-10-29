// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiScreen {
    /// `UIKit.UIScreen.bounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounds"))]
    pub fn bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.UIScreen.scale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scale"))]
    pub fn scale(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIScreen.availableModes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "availableModes"))]
    pub fn available_modes(&self) -> Vec<UiScreenMode> {
        match self.absent {}
    }

    /// `UIKit.UIScreen.preferredMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredMode"))]
    pub fn preferred_mode(&self) -> Option<UiScreenMode> {
        match self.absent {}
    }

    /// `UIKit.UIScreen.currentMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentMode"))]
    pub fn current_mode(&self) -> Option<UiScreenMode> {
        match self.absent {}
    }

    /// Sets `UIKit.UIScreen.currentMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentMode", set))]
    pub fn set_current_mode(&self, value: Option<&UiScreenMode>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScreen.overscanCompensation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "overscanCompensation"))]
    pub fn overscan_compensation(&self) -> UiScreenOverscanCompensation {
        match self.absent {}
    }

    /// Sets `UIKit.UIScreen.overscanCompensation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "overscanCompensation", set))]
    pub fn set_overscan_compensation(&self, value: UiScreenOverscanCompensation) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScreen.overscanCompensationInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "overscanCompensationInsets")
    )]
    pub fn overscan_compensation_insets(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// `UIKit.UIScreen.mirrored`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mirrored"))]
    pub fn mirrored(&self) -> Option<UiScreen> {
        match self.absent {}
    }
}

impl UiScreen {
    /// `UIKit.UIScreen.brightness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "brightness"))]
    pub fn brightness(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIScreen.brightness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "brightness", set))]
    pub fn set_brightness(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScreen.wantsSoftwareDimming`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wantsSoftwareDimming"))]
    pub fn wants_software_dimming(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIScreen.wantsSoftwareDimming`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wantsSoftwareDimming", set))]
    pub fn set_wants_software_dimming(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIScreen.nativeBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nativeBounds"))]
    pub fn native_bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.UIScreen.nativeScale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nativeScale"))]
    pub fn native_scale(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIScreen.maximumFramesPerSecond`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumFramesPerSecond"))]
    pub fn maximum_frames_per_second(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIScreen.calibratedLatency`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "calibratedLatency"))]
    pub fn calibrated_latency(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIScreen.referenceDisplayModeStatus`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "referenceDisplayModeStatus")
    )]
    pub fn reference_display_mode_status(&self) -> UiScreenReferenceDisplayModeStatus {
        match self.absent {}
    }

    /// `UIKit.UIScreen.currentEDRHeadroom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentEDRHeadroom"))]
    pub fn current_edr_headroom(&self) -> f64 {
        match self.absent {}
    }
}

impl UiScreen {
    /// `UIKit.UIScreen.potentialEDRHeadroom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "potentialEDRHeadroom"))]
    pub fn potential_edr_headroom(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIScreen.snapshotView(afterScreenUpdates:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "snapshotView(afterScreenUpdates:)")
    )]
    pub fn snapshot_view(&self, after_updates: bool) -> UiView {
        let _ = after_updates;
        match self.absent {}
    }

    /// `UIKit.UIScreen.modeDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "modeDidChangeNotification", nonisolated)
    )]
    pub fn mode_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIScreen.brightnessDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "brightnessDidChangeNotification", nonisolated)
    )]
    pub fn brightness_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIScreen.capturedDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "capturedDidChangeNotification", nonisolated)
    )]
    pub fn captured_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIScreen.referenceDisplayModeStatusDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "referenceDisplayModeStatusDidChangeNotification",
            nonisolated
        )
    )]
    pub fn reference_display_mode_status_did_change_notification(
        platform: Platform,
    ) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIScreen.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiScreen {
        main.never()
    }

    /// `UIKit.UIScreen.traitCollection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitCollection"))]
    pub fn trait_collection(&self) -> UiTraitCollection {
        match self.absent {}
    }
}
