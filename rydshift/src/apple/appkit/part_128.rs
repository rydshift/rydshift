// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCollectionViewScrollPosition {
    /// `AppKit.NSCollectionView.ScrollPosition.top`.
    pub const TOP: NsCollectionViewScrollPosition = NsCollectionViewScrollPosition(1);

    /// `AppKit.NSCollectionView.ScrollPosition.centeredVertically`.
    pub const CENTERED_VERTICALLY: NsCollectionViewScrollPosition =
        NsCollectionViewScrollPosition(2);

    /// `AppKit.NSCollectionView.ScrollPosition.bottom`.
    pub const BOTTOM: NsCollectionViewScrollPosition = NsCollectionViewScrollPosition(4);

    /// `AppKit.NSCollectionView.ScrollPosition.nearestHorizontalEdge`.
    pub const NEAREST_HORIZONTAL_EDGE: NsCollectionViewScrollPosition =
        NsCollectionViewScrollPosition(512);

    /// `AppKit.NSCollectionView.ScrollPosition.left`.
    pub const LEFT: NsCollectionViewScrollPosition = NsCollectionViewScrollPosition(8);

    /// `AppKit.NSCollectionView.ScrollPosition.centeredHorizontally`.
    pub const CENTERED_HORIZONTALLY: NsCollectionViewScrollPosition =
        NsCollectionViewScrollPosition(16);

    /// `AppKit.NSCollectionView.ScrollPosition.right`.
    pub const RIGHT: NsCollectionViewScrollPosition = NsCollectionViewScrollPosition(32);

    /// `AppKit.NSCollectionView.ScrollPosition.leadingEdge`.
    pub const LEADING_EDGE: NsCollectionViewScrollPosition = NsCollectionViewScrollPosition(64);

    /// `AppKit.NSCollectionView.ScrollPosition.trailingEdge`.
    pub const TRAILING_EDGE: NsCollectionViewScrollPosition = NsCollectionViewScrollPosition(128);

    /// `AppKit.NSCollectionView.ScrollPosition.nearestVerticalEdge`.
    pub const NEAREST_VERTICAL_EDGE: NsCollectionViewScrollPosition =
        NsCollectionViewScrollPosition(256);
}

/// `any AppKit.NSCollectionViewSectionHeaderView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSCollectionViewSectionHeaderView")
)]
pub struct AnyNsCollectionViewSectionHeaderView {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsCollectionViewSectionHeaderView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsCollectionViewSectionHeaderView {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsCollectionViewSectionHeaderView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSCollectionViewTransitionLayout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionViewTransitionLayout", main_actor)
)]
pub struct NsCollectionViewTransitionLayout {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionViewTransitionLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionViewTransitionLayout {
    /// The value as a `AppKit.NSCollectionViewLayout`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_collection_view_layout(&self) -> NsCollectionViewLayout {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCollectionViewTransitionLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionViewTransitionLayout> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionViewTransitionLayout) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCollectionViewTransitionLayout {
    /// `AppKit.NSCollectionViewTransitionLayout.transitionProgress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transitionProgress"))]
    pub fn transition_progress(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewTransitionLayout.transitionProgress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transitionProgress", set))]
    pub fn set_transition_progress(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewTransitionLayout.currentLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentLayout"))]
    pub fn current_layout(&self) -> NsCollectionViewLayout {
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewTransitionLayout.nextLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nextLayout"))]
    pub fn next_layout(&self) -> NsCollectionViewLayout {
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewTransitionLayout.init(currentLayout:nextLayout:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(currentLayout:nextLayout:)")
    )]
    pub fn with_current_layout_next_layout(
        main: MainThread,
        current_layout: &NsCollectionViewLayout,
        new_layout: &NsCollectionViewLayout,
    ) -> NsCollectionViewTransitionLayout {
        let _ = (current_layout, new_layout);
        main.never()
    }

    /// `AppKit.NSCollectionViewTransitionLayout.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(
        main: MainThread,
        coder: &NsCoder,
    ) -> Option<NsCollectionViewTransitionLayout> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSCollectionViewTransitionLayout.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsCollectionViewTransitionLayout {
        main.never()
    }
}

/// `AppKit.NSCollectionView.UpdateAction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSCollectionView.UpdateAction")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsCollectionViewUpdateAction(pub isize);

impl NsCollectionViewUpdateAction {
    /// `AppKit.NSCollectionView.UpdateAction.insert`.
    pub const INSERT: NsCollectionViewUpdateAction = NsCollectionViewUpdateAction(0);

    /// `AppKit.NSCollectionView.UpdateAction.delete`.
    pub const DELETE: NsCollectionViewUpdateAction = NsCollectionViewUpdateAction(1);

    /// `AppKit.NSCollectionView.UpdateAction.reload`.
    pub const RELOAD: NsCollectionViewUpdateAction = NsCollectionViewUpdateAction(2);

    /// `AppKit.NSCollectionView.UpdateAction.move`.
    pub const MOVE: NsCollectionViewUpdateAction = NsCollectionViewUpdateAction(3);

    /// `AppKit.NSCollectionView.UpdateAction.none`.
    pub const NONE: NsCollectionViewUpdateAction = NsCollectionViewUpdateAction(4);
}
