// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiView {
    /// `UIKit.UIView.isTransparentFocusItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTransparentFocusItem"))]
    pub fn is_transparent_focus_item(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIView.didHintFocusMovement(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didHintFocusMovement(_:)"))]
    pub fn did_hint_focus_movement(&self, hint: &UiFocusMovementHint) {
        let _ = hint;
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

/// `UIKit.UIViewAnimatingPosition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIViewAnimatingPosition")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiViewAnimatingPosition {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "end"))]
    End,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "start"))]
    Start,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "current"))]
    Current,
}

/// `UIKit.UIViewAnimatingState`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIViewAnimatingState"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiViewAnimatingState {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "inactive"))]
    Inactive,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "active"))]
    Active,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "stopped"))]
    Stopped,
}

/// `UIKit.UIView.AnimationCurve`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIView.AnimationCurve"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiViewAnimationCurve {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "easeInOut"))]
    EaseInOut,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "easeIn"))]
    EaseIn,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "easeOut"))]
    EaseOut,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "linear"))]
    Linear,
}

/// `UIKit.UIView.AnimationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIView.AnimationOptions")
)]
pub struct UiViewAnimationOptions {
    pub(crate) absent: Absent,
}

impl Clone for UiViewAnimationOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiViewAnimationOptions {
    /// `UIKit.UIView.AnimationOptions.layoutSubviews`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "layoutSubviews", main_actor)
    )]
    pub fn layout_subviews(main: MainThread) -> UiViewAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.AnimationOptions.allowUserInteraction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "allowUserInteraction", main_actor)
    )]
    pub fn allow_user_interaction(main: MainThread) -> UiViewAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.AnimationOptions.beginFromCurrentState`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "beginFromCurrentState", main_actor)
    )]
    pub fn begin_from_current_state(main: MainThread) -> UiViewAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.AnimationOptions.repeat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "repeat", main_actor))]
    pub fn repeat(main: MainThread) -> UiViewAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.AnimationOptions.autoreverse`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "autoreverse", main_actor)
    )]
    pub fn autoreverse(main: MainThread) -> UiViewAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.AnimationOptions.overrideInheritedDuration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "overrideInheritedDuration", main_actor)
    )]
    pub fn override_inherited_duration(main: MainThread) -> UiViewAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.AnimationOptions.overrideInheritedCurve`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "overrideInheritedCurve", main_actor)
    )]
    pub fn override_inherited_curve(main: MainThread) -> UiViewAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.AnimationOptions.allowAnimatedContent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "allowAnimatedContent", main_actor)
    )]
    pub fn allow_animated_content(main: MainThread) -> UiViewAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.AnimationOptions.showHideTransitionViews`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "showHideTransitionViews", main_actor)
    )]
    pub fn show_hide_transition_views(main: MainThread) -> UiViewAnimationOptions {
        main.never()
    }

    /// `UIKit.UIView.AnimationOptions.overrideInheritedOptions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "overrideInheritedOptions", main_actor)
    )]
    pub fn override_inherited_options(main: MainThread) -> UiViewAnimationOptions {
        main.never()
    }
}
