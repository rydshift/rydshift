// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any AppKit.NSCollectionViewPrefetching`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSCollectionViewPrefetching")
)]
pub struct AnyNsCollectionViewPrefetching {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsCollectionViewPrefetching {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsCollectionViewPrefetching {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsCollectionViewPrefetching) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsCollectionViewPrefetching {
    /// An object that conforms to `AppKit.NSCollectionViewPrefetching` by `value`'s impl of `NsCollectionViewPrefetching`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsCollectionViewPrefetching>(
        main: MainThread,
        value: T,
    ) -> AnyNsCollectionViewPrefetching {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSCollectionViewPrefetching`, which a type conforms to through an adapter: `AnyNsCollectionViewPrefetching::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSCollectionViewPrefetching")
)]
pub trait NsCollectionViewPrefetching: Sized + 'static {
    /// `AppKit.NSCollectionViewPrefetching.collectionView(_:cancelPrefetchingForItemsAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:cancelPrefetchingForItemsAt:)")
    )]
    fn collection_view_cancel_prefetching_for_items_at(
        &self,
        main: MainThread,
        collection_view: NsCollectionView,
        index_paths: Vec<IndexPath>,
    ) {
        let _ = (collection_view, index_paths);
        main.never()
    }

    /// `AppKit.NSCollectionViewPrefetching.collectionView(_:prefetchItemsAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "collectionView(_:prefetchItemsAt:)")
    )]
    fn collection_view_prefetch_items_at(
        &self,
        main: MainThread,
        collection_view: NsCollectionView,
        index_paths: Vec<IndexPath>,
    );
}

/// `AppKit.NSCollectionView.ScrollDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSCollectionView.ScrollDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsCollectionViewScrollDirection(pub isize);

impl NsCollectionViewScrollDirection {
    /// `AppKit.NSCollectionView.ScrollDirection.vertical`.
    pub const VERTICAL: NsCollectionViewScrollDirection = NsCollectionViewScrollDirection(0);

    /// `AppKit.NSCollectionView.ScrollDirection.horizontal`.
    pub const HORIZONTAL: NsCollectionViewScrollDirection = NsCollectionViewScrollDirection(1);
}

/// `AppKit.NSCollectionView.ScrollPosition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSCollectionView.ScrollPosition", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsCollectionViewScrollPosition(pub usize);

impl std::ops::BitOr for NsCollectionViewScrollPosition {
    type Output = NsCollectionViewScrollPosition;

    fn bitor(self, other: NsCollectionViewScrollPosition) -> NsCollectionViewScrollPosition {
        NsCollectionViewScrollPosition(self.0 | other.0)
    }
}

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
