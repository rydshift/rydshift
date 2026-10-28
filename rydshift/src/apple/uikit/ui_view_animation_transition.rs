// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UIViewConfigurationState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIViewConfigurationState")
)]
pub struct UiViewConfigurationState {
    pub(crate) absent: Absent,
}

impl Clone for UiViewConfigurationState {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiViewConfigurationState {
    /// `UIKit.UIViewConfigurationState.traitCollection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitCollection"))]
    pub fn trait_collection(&self) -> UiTraitCollection {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewConfigurationState.traitCollection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitCollection", set))]
    pub fn set_trait_collection(&mut self, value: &UiTraitCollection) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewConfigurationState.isDisabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDisabled"))]
    pub fn is_disabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewConfigurationState.isDisabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDisabled", set))]
    pub fn set_is_disabled(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewConfigurationState.isHighlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighlighted"))]
    pub fn is_highlighted(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewConfigurationState.isHighlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighlighted", set))]
    pub fn set_is_highlighted(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewConfigurationState.isSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelected"))]
    pub fn is_selected(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewConfigurationState.isSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelected", set))]
    pub fn set_is_selected(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewConfigurationState.isFocused`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFocused"))]
    pub fn is_focused(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewConfigurationState.isFocused`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFocused", set))]
    pub fn set_is_focused(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UiViewConfigurationState {
    /// `UIKit.UIViewConfigurationState.isPinned`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPinned"))]
    pub fn is_pinned(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewConfigurationState.isPinned`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPinned", set))]
    pub fn set_is_pinned(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewConfigurationState.init(traitCollection:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(traitCollection:)"))]
    pub fn with_trait_collection(
        platform: Platform,
        trait_collection: &UiTraitCollection,
    ) -> UiViewConfigurationState {
        let _ = trait_collection;
        platform.never()
    }

    /// `UIKit.UIViewConfigurationState.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIViewConfigurationState.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIViewConfigurationState.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}
