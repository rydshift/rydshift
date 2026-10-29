// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
        rydshift_tool::apple(static_property = "modeDidChangeNotification")
    )]
    pub fn mode_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIScreen.brightnessDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "brightnessDidChangeNotification")
    )]
    pub fn brightness_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIScreen.capturedDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "capturedDidChangeNotification")
    )]
    pub fn captured_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIScreen.referenceDisplayModeStatusDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "referenceDisplayModeStatusDidChangeNotification")
    )]
    pub fn reference_display_mode_status_did_change_notification(
        main: MainThread,
    ) -> NsNotificationName {
        main.never()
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

/// `UIKit.UIScreenEdgePanGestureRecognizer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIScreenEdgePanGestureRecognizer", main_actor)
)]
pub struct UiScreenEdgePanGestureRecognizer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiScreenEdgePanGestureRecognizer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiScreenEdgePanGestureRecognizer {
    /// The value as a `UIKit.UIPanGestureRecognizer`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_pan_gesture_recognizer(&self) -> UiPanGestureRecognizer {
        match self.absent {}
    }

    /// The value as a `UIKit.UIGestureRecognizer`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_gesture_recognizer(&self) -> UiGestureRecognizer {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIScreenEdgePanGestureRecognizer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiScreenEdgePanGestureRecognizer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiScreenEdgePanGestureRecognizer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiScreenEdgePanGestureRecognizer {
    /// `UIKit.UIScreenEdgePanGestureRecognizer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiScreenEdgePanGestureRecognizer {
        main.never()
    }

    /// `UIKit.UIScreenEdgePanGestureRecognizer.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(
        main: MainThread,
        coder: &NsCoder,
    ) -> Option<UiScreenEdgePanGestureRecognizer> {
        let _ = coder;
        main.never()
    }
}
