// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UICollectionView.ReorderingCadence`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UICollectionView.ReorderingCadence")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiCollectionViewReorderingCadence(pub isize);

impl UiCollectionViewReorderingCadence {
    /// `UIKit.UICollectionView.ReorderingCadence.immediate`.
    pub const IMMEDIATE: UiCollectionViewReorderingCadence = UiCollectionViewReorderingCadence(0);

    /// `UIKit.UICollectionView.ReorderingCadence.fast`.
    pub const FAST: UiCollectionViewReorderingCadence = UiCollectionViewReorderingCadence(1);

    /// `UIKit.UICollectionView.ReorderingCadence.slow`.
    pub const SLOW: UiCollectionViewReorderingCadence = UiCollectionViewReorderingCadence(2);
}

/// `UIKit.UICollectionView.ScrollDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UICollectionView.ScrollDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiCollectionViewScrollDirection(pub isize);

impl UiCollectionViewScrollDirection {
    /// `UIKit.UICollectionView.ScrollDirection.vertical`.
    pub const VERTICAL: UiCollectionViewScrollDirection = UiCollectionViewScrollDirection(0);

    /// `UIKit.UICollectionView.ScrollDirection.horizontal`.
    pub const HORIZONTAL: UiCollectionViewScrollDirection = UiCollectionViewScrollDirection(1);
}

/// `UIKit.UICollectionView.ScrollPosition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UICollectionView.ScrollPosition", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiCollectionViewScrollPosition(pub usize);

impl std::ops::BitOr for UiCollectionViewScrollPosition {
    type Output = UiCollectionViewScrollPosition;

    fn bitor(self, other: UiCollectionViewScrollPosition) -> UiCollectionViewScrollPosition {
        UiCollectionViewScrollPosition(self.0 | other.0)
    }
}

impl UiCollectionViewScrollPosition {
    /// `UIKit.UICollectionView.ScrollPosition.top`.
    pub const TOP: UiCollectionViewScrollPosition = UiCollectionViewScrollPosition(1);

    /// `UIKit.UICollectionView.ScrollPosition.centeredVertically`.
    pub const CENTERED_VERTICALLY: UiCollectionViewScrollPosition =
        UiCollectionViewScrollPosition(2);

    /// `UIKit.UICollectionView.ScrollPosition.bottom`.
    pub const BOTTOM: UiCollectionViewScrollPosition = UiCollectionViewScrollPosition(4);

    /// `UIKit.UICollectionView.ScrollPosition.left`.
    pub const LEFT: UiCollectionViewScrollPosition = UiCollectionViewScrollPosition(8);

    /// `UIKit.UICollectionView.ScrollPosition.centeredHorizontally`.
    pub const CENTERED_HORIZONTALLY: UiCollectionViewScrollPosition =
        UiCollectionViewScrollPosition(16);

    /// `UIKit.UICollectionView.ScrollPosition.right`.
    pub const RIGHT: UiCollectionViewScrollPosition = UiCollectionViewScrollPosition(32);
}

/// `UIKit.UICollectionView.SelfSizingInvalidation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UICollectionView.SelfSizingInvalidation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiCollectionViewSelfSizingInvalidation(pub isize);

impl UiCollectionViewSelfSizingInvalidation {
    /// `UIKit.UICollectionView.SelfSizingInvalidation.disabled`.
    pub const DISABLED: UiCollectionViewSelfSizingInvalidation =
        UiCollectionViewSelfSizingInvalidation(0);

    /// `UIKit.UICollectionView.SelfSizingInvalidation.enabled`.
    pub const ENABLED: UiCollectionViewSelfSizingInvalidation =
        UiCollectionViewSelfSizingInvalidation(1);

    /// `UIKit.UICollectionView.SelfSizingInvalidation.enabledIncludingConstraints`.
    pub const ENABLED_INCLUDING_CONSTRAINTS: UiCollectionViewSelfSizingInvalidation =
        UiCollectionViewSelfSizingInvalidation(2);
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

    /// `UIKit.UICollectionViewTransitionLayout.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCollectionViewTransitionLayout {
        main.never()
    }
}
