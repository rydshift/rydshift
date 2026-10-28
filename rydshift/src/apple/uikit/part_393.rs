// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiViewAnimationOptions {
    /// `UIKit.UIView.AnimationOptions.curveEaseInOut`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "curveEaseInOut", main_actor)
    )]
    pub fn curve_ease_in_out(main: MainThread) -> UiViewAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.AnimationOptions.curveEaseIn`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "curveEaseIn", main_actor)
    )]
    pub fn curve_ease_in(main: MainThread) -> UiViewAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.AnimationOptions.curveEaseOut`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "curveEaseOut", main_actor)
    )]
    pub fn curve_ease_out(main: MainThread) -> UiViewAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.AnimationOptions.curveLinear`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "curveLinear", main_actor)
    )]
    pub fn curve_linear(main: MainThread) -> UiViewAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.AnimationOptions.transitionFlipFromLeft`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "transitionFlipFromLeft", main_actor)
    )]
    pub fn transition_flip_from_left(main: MainThread) -> UiViewAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.AnimationOptions.transitionFlipFromRight`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "transitionFlipFromRight", main_actor)
    )]
    pub fn transition_flip_from_right(main: MainThread) -> UiViewAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.AnimationOptions.transitionCurlUp`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "transitionCurlUp", main_actor)
    )]
    pub fn transition_curl_up(main: MainThread) -> UiViewAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.AnimationOptions.transitionCurlDown`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "transitionCurlDown", main_actor)
    )]
    pub fn transition_curl_down(main: MainThread) -> UiViewAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.AnimationOptions.transitionCrossDissolve`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "transitionCrossDissolve", main_actor)
    )]
    pub fn transition_cross_dissolve(main: MainThread) -> UiViewAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.AnimationOptions.transitionFlipFromTop`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "transitionFlipFromTop", main_actor)
    )]
    pub fn transition_flip_from_top(main: MainThread) -> UiViewAnimationOptions {
        main.never()
    }
}

impl UiViewAnimationOptions {
    /// `UIKit.UIView.AnimationOptions.transitionFlipFromBottom`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "transitionFlipFromBottom", main_actor)
    )]
    pub fn transition_flip_from_bottom(main: MainThread) -> UiViewAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.AnimationOptions.preferredFramesPerSecond60`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "preferredFramesPerSecond60", main_actor)
    )]
    pub fn preferred_frames_per_second60(main: MainThread) -> UiViewAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.AnimationOptions.preferredFramesPerSecond30`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "preferredFramesPerSecond30", main_actor)
    )]
    pub fn preferred_frames_per_second30(main: MainThread) -> UiViewAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.AnimationOptions.flushUpdates`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "flushUpdates",
            main_actor,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn flush_updates(
        main: MainThread,
        since: SinceIos26_0Catalyst26_0,
    ) -> UiViewAnimationOptions {
        let _ = since;
        main.never()
    }
}

/// `UIKit.UIView.AnimationTransition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIView.AnimationTransition")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiViewAnimationTransition {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "flipFromLeft"))]
    FlipFromLeft,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "flipFromRight"))]
    FlipFromRight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "curlUp"))]
    CurlUp,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "curlDown"))]
    CurlDown,
}

/// `UIKit.UIView.AutoresizingMask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIView.AutoresizingMask")
)]
pub struct UiViewAutoresizingMask {
    pub(crate) absent: Absent,
}

impl Clone for UiViewAutoresizingMask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiViewAutoresizingMask {
    /// `UIKit.UIView.AutoresizingMask.flexibleLeftMargin`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "flexibleLeftMargin", main_actor)
    )]
    pub fn flexible_left_margin(main: MainThread) -> UiViewAutoresizingMask {
        main.never()
    }

    /// `UIKit.UIView.AutoresizingMask.flexibleWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "flexibleWidth", main_actor)
    )]
    pub fn flexible_width(main: MainThread) -> UiViewAutoresizingMask {
        main.never()
    }

    /// `UIKit.UIView.AutoresizingMask.flexibleRightMargin`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "flexibleRightMargin", main_actor)
    )]
    pub fn flexible_right_margin(main: MainThread) -> UiViewAutoresizingMask {
        main.never()
    }

    /// `UIKit.UIView.AutoresizingMask.flexibleTopMargin`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "flexibleTopMargin", main_actor)
    )]
    pub fn flexible_top_margin(main: MainThread) -> UiViewAutoresizingMask {
        main.never()
    }

    /// `UIKit.UIView.AutoresizingMask.flexibleHeight`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "flexibleHeight", main_actor)
    )]
    pub fn flexible_height(main: MainThread) -> UiViewAutoresizingMask {
        main.never()
    }

    /// `UIKit.UIView.AutoresizingMask.flexibleBottomMargin`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "flexibleBottomMargin", main_actor)
    )]
    pub fn flexible_bottom_margin(main: MainThread) -> UiViewAutoresizingMask {
        main.never()
    }
}
