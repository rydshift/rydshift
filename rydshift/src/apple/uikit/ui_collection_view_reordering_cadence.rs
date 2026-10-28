// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UICollectionView.ReorderingCadence`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UICollectionView.ReorderingCadence")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiCollectionViewReorderingCadence {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "immediate"))]
    Immediate,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fast"))]
    Fast,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "slow"))]
    Slow,
}

/// `UIKit.UICollectionView.ScrollDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UICollectionView.ScrollDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiCollectionViewScrollDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "vertical"))]
    Vertical,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "horizontal"))]
    Horizontal,
}

/// `UIKit.UICollectionView.ScrollPosition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UICollectionView.ScrollPosition")
)]
pub struct UiCollectionViewScrollPosition {
    pub(crate) absent: Absent,
}

impl Clone for UiCollectionViewScrollPosition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiCollectionViewScrollPosition {
    /// `UIKit.UICollectionView.ScrollPosition.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "top", main_actor))]
    pub fn top(main: MainThread) -> UiCollectionViewScrollPosition {
        main.never()
    }

    /// `UIKit.UICollectionView.ScrollPosition.centeredVertically`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "centeredVertically", main_actor)
    )]
    pub fn centered_vertically(main: MainThread) -> UiCollectionViewScrollPosition {
        main.never()
    }

    /// `UIKit.UICollectionView.ScrollPosition.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bottom", main_actor))]
    pub fn bottom(main: MainThread) -> UiCollectionViewScrollPosition {
        main.never()
    }

    /// `UIKit.UICollectionView.ScrollPosition.left`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "left", main_actor))]
    pub fn left(main: MainThread) -> UiCollectionViewScrollPosition {
        main.never()
    }

    /// `UIKit.UICollectionView.ScrollPosition.centeredHorizontally`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "centeredHorizontally", main_actor)
    )]
    pub fn centered_horizontally(main: MainThread) -> UiCollectionViewScrollPosition {
        main.never()
    }

    /// `UIKit.UICollectionView.ScrollPosition.right`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "right", main_actor))]
    pub fn right(main: MainThread) -> UiCollectionViewScrollPosition {
        main.never()
    }
}

/// `UIKit.UICollectionView.SelfSizingInvalidation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UICollectionView.SelfSizingInvalidation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiCollectionViewSelfSizingInvalidation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "disabled"))]
    Disabled,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "enabled"))]
    Enabled,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "enabledIncludingConstraints"))]
    EnabledIncludingConstraints,
}

/// `UIKit.UICollectionViewTransitionLayout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICollectionViewTransitionLayout", main_actor)
)]
pub struct UiCollectionViewTransitionLayout {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCollectionViewTransitionLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCollectionViewTransitionLayout {
    /// The value as a `UIKit.UICollectionViewLayout`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_collection_view_layout(&self) -> UiCollectionViewLayout {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICollectionViewTransitionLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCollectionViewTransitionLayout> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCollectionViewTransitionLayout) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCollectionViewTransitionLayout {
    /// `UIKit.UICollectionViewTransitionLayout.transitionProgress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transitionProgress"))]
    pub fn transition_progress(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewTransitionLayout.transitionProgress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transitionProgress", set))]
    pub fn set_transition_progress(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewTransitionLayout.currentLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentLayout"))]
    pub fn current_layout(&self) -> UiCollectionViewLayout {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewTransitionLayout.nextLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nextLayout"))]
    pub fn next_layout(&self) -> UiCollectionViewLayout {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewTransitionLayout.init(currentLayout:nextLayout:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(currentLayout:nextLayout:)")
    )]
    pub fn with_current_layout_next_layout(
        main: MainThread,
        current_layout: &UiCollectionViewLayout,
        new_layout: &UiCollectionViewLayout,
    ) -> UiCollectionViewTransitionLayout {
        let _ = (current_layout, new_layout);
        main.never()
    }

    /// `UIKit.UICollectionViewTransitionLayout.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(
        main: MainThread,
        coder: &NsCoder,
    ) -> Option<UiCollectionViewTransitionLayout> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UICollectionViewTransitionLayout.updateValue(_:forAnimatedKey:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "updateValue(_:forAnimatedKey:)")
    )]
    pub fn update_value(&self, value: f64, key: &str) {
        let _ = (value, key);
        match self.absent {}
    }

    /// `UIKit.UICollectionViewTransitionLayout.value(forAnimatedKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "value(forAnimatedKey:)"))]
    pub fn value(&self, key: &str) -> f64 {
        let _ = key;
        match self.absent {}
    }
}
