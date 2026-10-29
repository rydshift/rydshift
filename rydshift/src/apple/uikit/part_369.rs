// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiStackViewDistribution {
    /// `UIKit.UIStackView.Distribution.fill`.
    pub const FILL: UiStackViewDistribution = UiStackViewDistribution(0);

    /// `UIKit.UIStackView.Distribution.fillEqually`.
    pub const FILL_EQUALLY: UiStackViewDistribution = UiStackViewDistribution(1);

    /// `UIKit.UIStackView.Distribution.fillProportionally`.
    pub const FILL_PROPORTIONALLY: UiStackViewDistribution = UiStackViewDistribution(2);

    /// `UIKit.UIStackView.Distribution.equalSpacing`.
    pub const EQUAL_SPACING: UiStackViewDistribution = UiStackViewDistribution(3);

    /// `UIKit.UIStackView.Distribution.equalCentering`.
    pub const EQUAL_CENTERING: UiStackViewDistribution = UiStackViewDistribution(4);
}

/// `UIKit.UIStandardTextCursorView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIStandardTextCursorView", main_actor)
)]
pub struct UiStandardTextCursorView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiStandardTextCursorView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiStandardTextCursorView {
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

    /// The value, where `object` is a `UIKit.UIStandardTextCursorView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiStandardTextCursorView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiStandardTextCursorView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiStandardTextCursorView {
    /// `UIKit.UIStandardTextCursorView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiStandardTextCursorView {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UIStandardTextCursorView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiStandardTextCursorView> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIStandardTextCursorView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiStandardTextCursorView {
        main.never()
    }

    /// `UIKit.UIStandardTextCursorView.isBlinking`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBlinking"))]
    pub fn is_blinking(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIStandardTextCursorView.isBlinking`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBlinking", set))]
    pub fn set_is_blinking(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIStandardTextCursorView.resetBlinkAnimation()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resetBlinkAnimation()"))]
    pub fn reset_blink_animation(&self) {
        match self.absent {}
    }
}

/// `any UIKit.UIStateRestoring`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIStateRestoring", main_actor)
)]
pub struct AnyUiStateRestoring {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiStateRestoring {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiStateRestoring {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiStateRestoring) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiStateRestoring {
    /// An object that conforms to `UIKit.UIStateRestoring` by `value`'s impl of `UiStateRestoring`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiStateRestoring>(main: MainThread, value: T) -> AnyUiStateRestoring {
        let _ = value;
        main.never()
    }
}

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
