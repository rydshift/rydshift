// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiViewInvalidationsConstraints {
    /// `UIKit.UIView.Invalidations.Constraints.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> UiViewInvalidationsConstraints {
        main.never()
    }

    /// `UIKit.UIView.Invalidations.Constraints.invalidate(view:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidate(view:)", main_actor)
    )]
    pub fn invalidate(&self, main: MainThread, view: &UiView) {
        let _ = view;
        main.never()
    }
}

/// `UIKit.UIView.Invalidations.Display`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIView.Invalidations.Display")
)]
pub struct UiViewInvalidationsDisplay {
    pub(crate) absent: Absent,
}

impl Clone for UiViewInvalidationsDisplay {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiViewInvalidationsDisplay {
    /// `UIKit.UIView.Invalidations.Display.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> UiViewInvalidationsDisplay {
        main.never()
    }

    /// `UIKit.UIView.Invalidations.Display.invalidate(view:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidate(view:)", main_actor)
    )]
    pub fn invalidate(&self, main: MainThread, view: &UiView) {
        let _ = view;
        main.never()
    }
}

/// `UIKit.UIView.Invalidations.IntrinsicContentSize`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIView.Invalidations.IntrinsicContentSize")
)]
pub struct UiViewInvalidationsIntrinsicContentSize {
    pub(crate) absent: Absent,
}

impl Clone for UiViewInvalidationsIntrinsicContentSize {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiViewInvalidationsIntrinsicContentSize {
    /// `UIKit.UIView.Invalidations.IntrinsicContentSize.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> UiViewInvalidationsIntrinsicContentSize {
        main.never()
    }

    /// `UIKit.UIView.Invalidations.IntrinsicContentSize.invalidate(view:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidate(view:)", main_actor)
    )]
    pub fn invalidate(&self, main: MainThread, view: &UiView) {
        let _ = view;
        main.never()
    }
}

/// `UIKit.UIView.Invalidations.Layout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIView.Invalidations.Layout")
)]
pub struct UiViewInvalidationsLayout {
    pub(crate) absent: Absent,
}

impl Clone for UiViewInvalidationsLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiViewInvalidationsLayout {
    /// `UIKit.UIView.Invalidations.Layout.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> UiViewInvalidationsLayout {
        main.never()
    }

    /// `UIKit.UIView.Invalidations.Layout.invalidate(view:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidate(view:)", main_actor)
    )]
    pub fn invalidate(&self, main: MainThread, view: &UiView) {
        let _ = view;
        main.never()
    }
}

/// `UIKit.UIView.KeyframeAnimationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIView.KeyframeAnimationOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiViewKeyframeAnimationOptions(pub usize);

impl std::ops::BitOr for UiViewKeyframeAnimationOptions {
    type Output = UiViewKeyframeAnimationOptions;

    fn bitor(self, other: UiViewKeyframeAnimationOptions) -> UiViewKeyframeAnimationOptions {
        UiViewKeyframeAnimationOptions(self.0 | other.0)
    }
}

impl UiViewKeyframeAnimationOptions {
    /// `UIKit.UIView.KeyframeAnimationOptions.layoutSubviews`.
    pub const LAYOUT_SUBVIEWS: UiViewKeyframeAnimationOptions = UiViewKeyframeAnimationOptions(1);

    /// `UIKit.UIView.KeyframeAnimationOptions.allowUserInteraction`.
    pub const ALLOW_USER_INTERACTION: UiViewKeyframeAnimationOptions =
        UiViewKeyframeAnimationOptions(2);

    /// `UIKit.UIView.KeyframeAnimationOptions.beginFromCurrentState`.
    pub const BEGIN_FROM_CURRENT_STATE: UiViewKeyframeAnimationOptions =
        UiViewKeyframeAnimationOptions(4);

    /// `UIKit.UIView.KeyframeAnimationOptions.repeat`.
    pub const REPEAT: UiViewKeyframeAnimationOptions = UiViewKeyframeAnimationOptions(8);

    /// `UIKit.UIView.KeyframeAnimationOptions.autoreverse`.
    pub const AUTOREVERSE: UiViewKeyframeAnimationOptions = UiViewKeyframeAnimationOptions(16);

    /// `UIKit.UIView.KeyframeAnimationOptions.overrideInheritedDuration`.
    pub const OVERRIDE_INHERITED_DURATION: UiViewKeyframeAnimationOptions =
        UiViewKeyframeAnimationOptions(32);

    /// `UIKit.UIView.KeyframeAnimationOptions.overrideInheritedOptions`.
    pub const OVERRIDE_INHERITED_OPTIONS: UiViewKeyframeAnimationOptions =
        UiViewKeyframeAnimationOptions(512);

    /// `UIKit.UIView.KeyframeAnimationOptions.calculationModeLinear`.
    pub const CALCULATION_MODE_LINEAR: UiViewKeyframeAnimationOptions =
        UiViewKeyframeAnimationOptions(0);

    /// `UIKit.UIView.KeyframeAnimationOptions.calculationModeDiscrete`.
    pub const CALCULATION_MODE_DISCRETE: UiViewKeyframeAnimationOptions =
        UiViewKeyframeAnimationOptions(1024);

    /// `UIKit.UIView.KeyframeAnimationOptions.calculationModePaced`.
    pub const CALCULATION_MODE_PACED: UiViewKeyframeAnimationOptions =
        UiViewKeyframeAnimationOptions(2048);

    /// `UIKit.UIView.KeyframeAnimationOptions.calculationModeCubic`.
    pub const CALCULATION_MODE_CUBIC: UiViewKeyframeAnimationOptions =
        UiViewKeyframeAnimationOptions(3072);

    /// `UIKit.UIView.KeyframeAnimationOptions.calculationModeCubicPaced`.
    pub const CALCULATION_MODE_CUBIC_PACED: UiViewKeyframeAnimationOptions =
        UiViewKeyframeAnimationOptions(4096);
}

/// `UIKit.UIViewPrintFormatter`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIViewPrintFormatter"))]
pub struct UiViewPrintFormatter {
    pub(crate) absent: Absent,
}

impl Clone for UiViewPrintFormatter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiViewPrintFormatter {
    /// The value as a `UIKit.UIPrintFormatter`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_print_formatter(&self) -> UiPrintFormatter {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIViewPrintFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiViewPrintFormatter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiViewPrintFormatter) -> bool {
        let _ = other;
        match self.absent {}
    }
}
