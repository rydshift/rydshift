// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIView.AnimationTransition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIView.AnimationTransition")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiViewAnimationTransition(pub isize);

impl UiViewAnimationTransition {
    /// `UIKit.UIView.AnimationTransition.none`.
    pub const NONE: UiViewAnimationTransition = UiViewAnimationTransition(0);

    /// `UIKit.UIView.AnimationTransition.flipFromLeft`.
    pub const FLIP_FROM_LEFT: UiViewAnimationTransition = UiViewAnimationTransition(1);

    /// `UIKit.UIView.AnimationTransition.flipFromRight`.
    pub const FLIP_FROM_RIGHT: UiViewAnimationTransition = UiViewAnimationTransition(2);

    /// `UIKit.UIView.AnimationTransition.curlUp`.
    pub const CURL_UP: UiViewAnimationTransition = UiViewAnimationTransition(3);

    /// `UIKit.UIView.AnimationTransition.curlDown`.
    pub const CURL_DOWN: UiViewAnimationTransition = UiViewAnimationTransition(4);
}

/// `UIKit.UIView.AutoresizingMask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIView.AutoresizingMask", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiViewAutoresizingMask(pub usize);

impl std::ops::BitOr for UiViewAutoresizingMask {
    type Output = UiViewAutoresizingMask;

    fn bitor(self, other: UiViewAutoresizingMask) -> UiViewAutoresizingMask {
        UiViewAutoresizingMask(self.0 | other.0)
    }
}

impl UiViewAutoresizingMask {
    /// `UIKit.UIView.AutoresizingMask.flexibleLeftMargin`.
    pub const FLEXIBLE_LEFT_MARGIN: UiViewAutoresizingMask = UiViewAutoresizingMask(1);

    /// `UIKit.UIView.AutoresizingMask.flexibleWidth`.
    pub const FLEXIBLE_WIDTH: UiViewAutoresizingMask = UiViewAutoresizingMask(2);

    /// `UIKit.UIView.AutoresizingMask.flexibleRightMargin`.
    pub const FLEXIBLE_RIGHT_MARGIN: UiViewAutoresizingMask = UiViewAutoresizingMask(4);

    /// `UIKit.UIView.AutoresizingMask.flexibleTopMargin`.
    pub const FLEXIBLE_TOP_MARGIN: UiViewAutoresizingMask = UiViewAutoresizingMask(8);

    /// `UIKit.UIView.AutoresizingMask.flexibleHeight`.
    pub const FLEXIBLE_HEIGHT: UiViewAutoresizingMask = UiViewAutoresizingMask(16);

    /// `UIKit.UIView.AutoresizingMask.flexibleBottomMargin`.
    pub const FLEXIBLE_BOTTOM_MARGIN: UiViewAutoresizingMask = UiViewAutoresizingMask(32);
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

/// `UIKit.UIView.ContentMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIView.ContentMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiViewContentMode(pub isize);
