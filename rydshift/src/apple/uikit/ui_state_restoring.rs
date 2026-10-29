// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIStateRestoring`, which a type conforms to through an adapter: `AnyUiStateRestoring::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "UIKit.UIStateRestoring"))]
pub trait UiStateRestoring: Sized + 'static {
    /// `UIKit.UIStateRestoring.applicationFinishedRestoringState()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "applicationFinishedRestoringState()")
    )]
    fn application_finished_restoring_state(&self, main: MainThread) {
        main.never()
    }

    /// `UIKit.UIStateRestoring.decodeRestorableState(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "decodeRestorableState(with:)")
    )]
    fn decode_restorable_state(&self, main: MainThread, coder: NsCoder) {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIStateRestoring.encodeRestorableState(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "encodeRestorableState(with:)")
    )]
    fn encode_restorable_state(&self, main: MainThread, coder: NsCoder) {
        let _ = coder;
        main.never()
    }
}

/// `UIKit.UIStatusBarAnimation`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIStatusBarAnimation"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiStatusBarAnimation(pub isize);

impl UiStatusBarAnimation {
    /// `UIKit.UIStatusBarAnimation.none`.
    pub const NONE: UiStatusBarAnimation = UiStatusBarAnimation(0);

    /// `UIKit.UIStatusBarAnimation.fade`.
    pub const FADE: UiStatusBarAnimation = UiStatusBarAnimation(1);

    /// `UIKit.UIStatusBarAnimation.slide`.
    pub const SLIDE: UiStatusBarAnimation = UiStatusBarAnimation(2);
}

/// `UIKit.UIStatusBarManager`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIStatusBarManager", main_actor)
)]
pub struct UiStatusBarManager {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiStatusBarManager {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiStatusBarManager {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIStatusBarManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiStatusBarManager> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiStatusBarManager) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiStatusBarManager {
    /// `UIKit.UIStatusBarManager.statusBarStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "statusBarStyle"))]
    pub fn status_bar_style(&self) -> UiStatusBarStyle {
        match self.absent {}
    }

    /// `UIKit.UIStatusBarManager.isStatusBarHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isStatusBarHidden"))]
    pub fn is_status_bar_hidden(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIStatusBarManager.statusBarFrame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "statusBarFrame"))]
    pub fn status_bar_frame(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.UIStatusBarManager.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiStatusBarManager {
        main.never()
    }
}

/// `UIKit.UIStatusBarStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIStatusBarStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiStatusBarStyle(pub isize);

impl UiStatusBarStyle {
    /// `UIKit.UIStatusBarStyle.default`.
    pub const DEFAULT: UiStatusBarStyle = UiStatusBarStyle(0);

    /// `UIKit.UIStatusBarStyle.lightContent`.
    pub const LIGHT_CONTENT: UiStatusBarStyle = UiStatusBarStyle(1);

    /// `UIKit.UIStatusBarStyle.darkContent`.
    pub const DARK_CONTENT: UiStatusBarStyle = UiStatusBarStyle(3);
}

/// `UIKit.UIStepper`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIStepper", main_actor))]
pub struct UiStepper {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiStepper {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiStepper {
    /// The value as a `UIKit.UIControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_control(&self) -> UiControl {
        match self.absent {}
    }

    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIStepper`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiStepper> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiStepper) -> bool {
        let _ = other;
        match self.absent {}
    }
}
