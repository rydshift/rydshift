// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
    rydshift_tool::apple(structure = "UIKit.UIView.KeyframeAnimationOptions")
)]
pub struct UiViewKeyframeAnimationOptions {
    pub(crate) absent: Absent,
}

impl Clone for UiViewKeyframeAnimationOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiViewKeyframeAnimationOptions {
    /// `UIKit.UIView.KeyframeAnimationOptions.layoutSubviews`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "layoutSubviews", main_actor)
    )]
    pub fn layout_subviews(main: MainThread) -> UiViewKeyframeAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.KeyframeAnimationOptions.allowUserInteraction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "allowUserInteraction", main_actor)
    )]
    pub fn allow_user_interaction(main: MainThread) -> UiViewKeyframeAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.KeyframeAnimationOptions.beginFromCurrentState`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "beginFromCurrentState", main_actor)
    )]
    pub fn begin_from_current_state(main: MainThread) -> UiViewKeyframeAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.KeyframeAnimationOptions.repeat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "repeat", main_actor))]
    pub fn repeat(main: MainThread) -> UiViewKeyframeAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.KeyframeAnimationOptions.autoreverse`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "autoreverse", main_actor)
    )]
    pub fn autoreverse(main: MainThread) -> UiViewKeyframeAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.KeyframeAnimationOptions.overrideInheritedDuration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "overrideInheritedDuration", main_actor)
    )]
    pub fn override_inherited_duration(main: MainThread) -> UiViewKeyframeAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.KeyframeAnimationOptions.overrideInheritedOptions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "overrideInheritedOptions", main_actor)
    )]
    pub fn override_inherited_options(main: MainThread) -> UiViewKeyframeAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.KeyframeAnimationOptions.calculationModeLinear`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "calculationModeLinear", main_actor)
    )]
    pub fn calculation_mode_linear(main: MainThread) -> UiViewKeyframeAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.KeyframeAnimationOptions.calculationModeDiscrete`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "calculationModeDiscrete", main_actor)
    )]
    pub fn calculation_mode_discrete(main: MainThread) -> UiViewKeyframeAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.KeyframeAnimationOptions.calculationModePaced`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "calculationModePaced", main_actor)
    )]
    pub fn calculation_mode_paced(main: MainThread) -> UiViewKeyframeAnimationOptions {
        main.never()
    }
}

impl UiViewKeyframeAnimationOptions {
    /// `UIKit.UIView.KeyframeAnimationOptions.calculationModeCubic`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "calculationModeCubic", main_actor)
    )]
    pub fn calculation_mode_cubic(main: MainThread) -> UiViewKeyframeAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.KeyframeAnimationOptions.calculationModeCubicPaced`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "calculationModeCubicPaced", main_actor)
    )]
    pub fn calculation_mode_cubic_paced(main: MainThread) -> UiViewKeyframeAnimationOptions {
        main.never()
    }
}
