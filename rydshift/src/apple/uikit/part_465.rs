// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiView {
    /// `UIKit.UIView.didHintFocusMovement(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didHintFocusMovement(_:)"))]
    pub fn did_hint_focus_movement(&self, hint: &UiFocusMovementHint) {
        let _ = hint;
        match self.absent {}
    }

    /// `UIKit.UIView.focusItems(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "focusItems(in:)"))]
    pub fn focus_items(&self, rect: CgRect) -> Vec<AnyUiFocusItem> {
        let _ = rect;
        match self.absent {}
    }

    /// `UIKit.UIView.frame(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "frame(in:)"))]
    pub fn frame_in(&self, reference_view: &UiView) -> Option<CgRect> {
        let _ = reference_view;
        match self.absent {}
    }

    /// `UIKit.UIView.traitCollection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitCollection"))]
    pub fn trait_collection(&self) -> UiTraitCollection {
        match self.absent {}
    }

    /// `UIKit.UIView.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `any UIKit.UIViewAnimating`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIViewAnimating", main_actor)
)]
pub struct AnyUiViewAnimating {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiViewAnimating {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiViewAnimating {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiViewAnimating) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIViewAnimatingPosition`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIViewAnimatingPosition"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiViewAnimatingPosition(pub isize);

impl UiViewAnimatingPosition {
    /// `UIKit.UIViewAnimatingPosition.end`.
    pub const END: UiViewAnimatingPosition = UiViewAnimatingPosition(0);

    /// `UIKit.UIViewAnimatingPosition.start`.
    pub const START: UiViewAnimatingPosition = UiViewAnimatingPosition(1);

    /// `UIKit.UIViewAnimatingPosition.current`.
    pub const CURRENT: UiViewAnimatingPosition = UiViewAnimatingPosition(2);
}

/// `UIKit.UIViewAnimatingState`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIViewAnimatingState"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiViewAnimatingState(pub isize);

impl UiViewAnimatingState {
    /// `UIKit.UIViewAnimatingState.inactive`.
    pub const INACTIVE: UiViewAnimatingState = UiViewAnimatingState(0);

    /// `UIKit.UIViewAnimatingState.active`.
    pub const ACTIVE: UiViewAnimatingState = UiViewAnimatingState(1);

    /// `UIKit.UIViewAnimatingState.stopped`.
    pub const STOPPED: UiViewAnimatingState = UiViewAnimatingState(2);
}

/// `UIKit.UIView.AnimationCurve`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIView.AnimationCurve"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiViewAnimationCurve(pub isize);

impl UiViewAnimationCurve {
    /// `UIKit.UIView.AnimationCurve.easeInOut`.
    pub const EASE_IN_OUT: UiViewAnimationCurve = UiViewAnimationCurve(0);

    /// `UIKit.UIView.AnimationCurve.easeIn`.
    pub const EASE_IN: UiViewAnimationCurve = UiViewAnimationCurve(1);

    /// `UIKit.UIView.AnimationCurve.easeOut`.
    pub const EASE_OUT: UiViewAnimationCurve = UiViewAnimationCurve(2);

    /// `UIKit.UIView.AnimationCurve.linear`.
    pub const LINEAR: UiViewAnimationCurve = UiViewAnimationCurve(3);
}

/// `UIKit.UIView.AnimationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIView.AnimationOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiViewAnimationOptions(pub usize);

impl std::ops::BitOr for UiViewAnimationOptions {
    type Output = UiViewAnimationOptions;

    fn bitor(self, other: UiViewAnimationOptions) -> UiViewAnimationOptions {
        UiViewAnimationOptions(self.0 | other.0)
    }
}

impl UiViewAnimationOptions {
    /// `UIKit.UIView.AnimationOptions.layoutSubviews`.
    pub const LAYOUT_SUBVIEWS: UiViewAnimationOptions = UiViewAnimationOptions(1);

    /// `UIKit.UIView.AnimationOptions.allowUserInteraction`.
    pub const ALLOW_USER_INTERACTION: UiViewAnimationOptions = UiViewAnimationOptions(2);

    /// `UIKit.UIView.AnimationOptions.beginFromCurrentState`.
    pub const BEGIN_FROM_CURRENT_STATE: UiViewAnimationOptions = UiViewAnimationOptions(4);

    /// `UIKit.UIView.AnimationOptions.repeat`.
    pub const REPEAT: UiViewAnimationOptions = UiViewAnimationOptions(8);

    /// `UIKit.UIView.AnimationOptions.autoreverse`.
    pub const AUTOREVERSE: UiViewAnimationOptions = UiViewAnimationOptions(16);

    /// `UIKit.UIView.AnimationOptions.overrideInheritedDuration`.
    pub const OVERRIDE_INHERITED_DURATION: UiViewAnimationOptions = UiViewAnimationOptions(32);

    /// `UIKit.UIView.AnimationOptions.overrideInheritedCurve`.
    pub const OVERRIDE_INHERITED_CURVE: UiViewAnimationOptions = UiViewAnimationOptions(64);

    /// `UIKit.UIView.AnimationOptions.allowAnimatedContent`.
    pub const ALLOW_ANIMATED_CONTENT: UiViewAnimationOptions = UiViewAnimationOptions(128);

    /// `UIKit.UIView.AnimationOptions.showHideTransitionViews`.
    pub const SHOW_HIDE_TRANSITION_VIEWS: UiViewAnimationOptions = UiViewAnimationOptions(256);

    /// `UIKit.UIView.AnimationOptions.overrideInheritedOptions`.
    pub const OVERRIDE_INHERITED_OPTIONS: UiViewAnimationOptions = UiViewAnimationOptions(512);

    /// `UIKit.UIView.AnimationOptions.curveEaseInOut`.
    pub const CURVE_EASE_IN_OUT: UiViewAnimationOptions = UiViewAnimationOptions(0);

    /// `UIKit.UIView.AnimationOptions.curveEaseIn`.
    pub const CURVE_EASE_IN: UiViewAnimationOptions = UiViewAnimationOptions(65536);

    /// `UIKit.UIView.AnimationOptions.curveEaseOut`.
    pub const CURVE_EASE_OUT: UiViewAnimationOptions = UiViewAnimationOptions(131072);

    /// `UIKit.UIView.AnimationOptions.curveLinear`.
    pub const CURVE_LINEAR: UiViewAnimationOptions = UiViewAnimationOptions(196608);

    /// `UIKit.UIView.AnimationOptions.transitionFlipFromLeft`.
    pub const TRANSITION_FLIP_FROM_LEFT: UiViewAnimationOptions = UiViewAnimationOptions(1048576);

    /// `UIKit.UIView.AnimationOptions.transitionFlipFromRight`.
    pub const TRANSITION_FLIP_FROM_RIGHT: UiViewAnimationOptions = UiViewAnimationOptions(2097152);

    /// `UIKit.UIView.AnimationOptions.transitionCurlUp`.
    pub const TRANSITION_CURL_UP: UiViewAnimationOptions = UiViewAnimationOptions(3145728);

    /// `UIKit.UIView.AnimationOptions.transitionCurlDown`.
    pub const TRANSITION_CURL_DOWN: UiViewAnimationOptions = UiViewAnimationOptions(4194304);

    /// `UIKit.UIView.AnimationOptions.transitionCrossDissolve`.
    pub const TRANSITION_CROSS_DISSOLVE: UiViewAnimationOptions = UiViewAnimationOptions(5242880);

    /// `UIKit.UIView.AnimationOptions.transitionFlipFromTop`.
    pub const TRANSITION_FLIP_FROM_TOP: UiViewAnimationOptions = UiViewAnimationOptions(6291456);

    /// `UIKit.UIView.AnimationOptions.transitionFlipFromBottom`.
    pub const TRANSITION_FLIP_FROM_BOTTOM: UiViewAnimationOptions = UiViewAnimationOptions(7340032);

    /// `UIKit.UIView.AnimationOptions.preferredFramesPerSecond60`.
    pub const PREFERRED_FRAMES_PER_SECOND_60: UiViewAnimationOptions =
        UiViewAnimationOptions(50331648);

    /// `UIKit.UIView.AnimationOptions.preferredFramesPerSecond30`.
    pub const PREFERRED_FRAMES_PER_SECOND_30: UiViewAnimationOptions =
        UiViewAnimationOptions(117440512);

    /// `UIKit.UIView.AnimationOptions.flushUpdates`.
    pub const FLUSH_UPDATES: UiViewAnimationOptions = UiViewAnimationOptions(268435456);
}
