// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCollectionViewLayoutAttributes {
    /// `AppKit.NSCollectionViewLayoutAttributes.frame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frame"))]
    pub fn frame(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewLayoutAttributes.frame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frame", set))]
    pub fn set_frame(&self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayoutAttributes.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "size"))]
    pub fn size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewLayoutAttributes.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "size", set))]
    pub fn set_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayoutAttributes.alpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alpha"))]
    pub fn alpha(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewLayoutAttributes.alpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alpha", set))]
    pub fn set_alpha(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayoutAttributes.zIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "zIndex"))]
    pub fn z_index(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewLayoutAttributes.zIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "zIndex", set))]
    pub fn set_z_index(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayoutAttributes.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewLayoutAttributes.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsCollectionViewLayoutAttributes {
    /// `AppKit.NSCollectionViewLayoutAttributes.indexPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indexPath"))]
    pub fn index_path(&self) -> Option<IndexPath> {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewLayoutAttributes.indexPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indexPath", set))]
    pub fn set_index_path(&self, value: Option<&IndexPath>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayoutAttributes.representedElementCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "representedElementCategory")
    )]
    pub fn represented_element_category(&self) -> NsCollectionElementCategory {
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayoutAttributes.representedElementKind`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "representedElementKind"))]
    pub fn represented_element_kind(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewLayoutAttributes.init(forItemWith:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forItemWith:)"))]
    pub fn with_for_item_with(
        main: MainThread,
        index_path: &IndexPath,
    ) -> NsCollectionViewLayoutAttributes {
        let _ = index_path;
        main.never()
    }

    /// `AppKit.NSCollectionViewLayoutAttributes.init(forInterItemGapBefore:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forInterItemGapBefore:)"))]
    pub fn with_for_inter_item_gap_before(
        main: MainThread,
        index_path: &IndexPath,
    ) -> NsCollectionViewLayoutAttributes {
        let _ = index_path;
        main.never()
    }

    /// `AppKit.NSCollectionViewLayoutAttributes.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsCollectionViewLayoutAttributes {
        main.never()
    }
}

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
