// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSCollectionViewLayoutInvalidationContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionViewLayoutInvalidationContext", main_actor)
)]
pub struct NsCollectionViewLayoutInvalidationContext {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionViewLayoutInvalidationContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionViewLayoutInvalidationContext {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCollectionViewLayoutInvalidationContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionViewLayoutInvalidationContext> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionViewLayoutInvalidationContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCollectionViewLayoutInvalidationContext {
    /// `AppKit.NSCollectionViewLayoutInvalidationContext.invalidateEverything`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "invalidateEverything"))]
    pub fn invalidate_everything(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayoutInvalidationContext.invalidateDataSourceCounts`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "invalidateDataSourceCounts")
    )]
    pub fn invalidate_data_source_counts(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayoutInvalidationContext.contentOffsetAdjustment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentOffsetAdjustment"))]
    pub fn content_offset_adjustment(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewLayoutInvalidationContext.contentOffsetAdjustment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentOffsetAdjustment", set)
    )]
    pub fn set_content_offset_adjustment(&self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayoutInvalidationContext.contentSizeAdjustment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentSizeAdjustment"))]
    pub fn content_size_adjustment(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewLayoutInvalidationContext.contentSizeAdjustment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentSizeAdjustment", set)
    )]
    pub fn set_content_size_adjustment(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayoutInvalidationContext.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsCollectionViewLayoutInvalidationContext {
        main.never()
    }
}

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
    optional_requirement!("collectionView(_:cancelPrefetchingForItemsAt:)" fn collection_view_cancel_prefetching_for_items_at(&self, main: MainThread, collection_view: NsCollectionView, index_paths: Vec<IndexPath>));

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
