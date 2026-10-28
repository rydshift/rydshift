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

/// `AppKit.NSCollectionView.ScrollDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSCollectionView.ScrollDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsCollectionViewScrollDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "vertical"))]
    Vertical,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "horizontal"))]
    Horizontal,
}

/// `AppKit.NSCollectionView.ScrollPosition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSCollectionView.ScrollPosition")
)]
pub struct NsCollectionViewScrollPosition {
    pub(crate) absent: Absent,
}

impl Clone for NsCollectionViewScrollPosition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsCollectionViewScrollPosition {
    /// `AppKit.NSCollectionView.ScrollPosition.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "top", main_actor))]
    pub fn top(main: MainThread) -> NsCollectionViewScrollPosition {
        main.never()
    }

    /// `AppKit.NSCollectionView.ScrollPosition.centeredVertically`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "centeredVertically", main_actor)
    )]
    pub fn centered_vertically(main: MainThread) -> NsCollectionViewScrollPosition {
        main.never()
    }

    /// `AppKit.NSCollectionView.ScrollPosition.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bottom", main_actor))]
    pub fn bottom(main: MainThread) -> NsCollectionViewScrollPosition {
        main.never()
    }

    /// `AppKit.NSCollectionView.ScrollPosition.nearestHorizontalEdge`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "nearestHorizontalEdge", main_actor)
    )]
    pub fn nearest_horizontal_edge(main: MainThread) -> NsCollectionViewScrollPosition {
        main.never()
    }

    /// `AppKit.NSCollectionView.ScrollPosition.left`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "left", main_actor))]
    pub fn left(main: MainThread) -> NsCollectionViewScrollPosition {
        main.never()
    }

    /// `AppKit.NSCollectionView.ScrollPosition.centeredHorizontally`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "centeredHorizontally", main_actor)
    )]
    pub fn centered_horizontally(main: MainThread) -> NsCollectionViewScrollPosition {
        main.never()
    }

    /// `AppKit.NSCollectionView.ScrollPosition.right`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "right", main_actor))]
    pub fn right(main: MainThread) -> NsCollectionViewScrollPosition {
        main.never()
    }

    /// `AppKit.NSCollectionView.ScrollPosition.leadingEdge`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "leadingEdge", main_actor)
    )]
    pub fn leading_edge(main: MainThread) -> NsCollectionViewScrollPosition {
        main.never()
    }

    /// `AppKit.NSCollectionView.ScrollPosition.trailingEdge`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "trailingEdge", main_actor)
    )]
    pub fn trailing_edge(main: MainThread) -> NsCollectionViewScrollPosition {
        main.never()
    }

    /// `AppKit.NSCollectionView.ScrollPosition.nearestVerticalEdge`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "nearestVerticalEdge", main_actor)
    )]
    pub fn nearest_vertical_edge(main: MainThread) -> NsCollectionViewScrollPosition {
        main.never()
    }
}
