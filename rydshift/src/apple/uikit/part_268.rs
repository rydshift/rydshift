// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UIScreenMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIScreenMode"))]
pub struct UiScreenMode {
    pub(crate) absent: Absent,
}

impl Clone for UiScreenMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiScreenMode {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIScreenMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiScreenMode> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiScreenMode) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiScreenMode {
    /// `UIKit.UIScreenMode.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "size"))]
    pub fn size(&self) -> CgSize {
        match self.absent {}
    }

    /// `UIKit.UIScreenMode.pixelAspectRatio`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pixelAspectRatio"))]
    pub fn pixel_aspect_ratio(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIScreenMode.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiScreenMode {
        platform.never()
    }
}

/// `UIKit.UIScreen.OverscanCompensation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIScreen.OverscanCompensation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiScreenOverscanCompensation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "scale"))]
    Scale,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "insetBounds"))]
    InsetBounds,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
}

/// `UIKit.UIScreen.ReferenceDisplayModeStatus`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIScreen.ReferenceDisplayModeStatus")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiScreenReferenceDisplayModeStatus {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "notSupported"))]
    NotSupported,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "notEnabled"))]
    NotEnabled,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "limited"))]
    Limited,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "enabled"))]
    Enabled,
}
