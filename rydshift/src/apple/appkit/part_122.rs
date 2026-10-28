// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCollectionViewFlowLayout {
    /// `AppKit.NSCollectionViewFlowLayout.section(atIndexIsCollapsed:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "section(atIndexIsCollapsed:)")
    )]
    pub fn section(&self, section_index: isize) -> bool {
        let _ = section_index;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewFlowLayout.collapseSection(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "collapseSection(at:)"))]
    pub fn collapse_section(&self, section_index: isize) {
        let _ = section_index;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewFlowLayout.expandSection(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "expandSection(at:)"))]
    pub fn expand_section(&self, section_index: isize) {
        let _ = section_index;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewFlowLayout.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsCollectionViewFlowLayout> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSCollectionViewFlowLayout.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsCollectionViewFlowLayout {
        main.never()
    }
}

/// `AppKit.NSCollectionViewFlowLayoutInvalidationContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "AppKit.NSCollectionViewFlowLayoutInvalidationContext",
        main_actor
    )
)]
pub struct NsCollectionViewFlowLayoutInvalidationContext {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionViewFlowLayoutInvalidationContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionViewFlowLayoutInvalidationContext {
    /// The value as a `AppKit.NSCollectionViewLayoutInvalidationContext`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_collection_view_layout_invalidation_context(
        &self,
    ) -> NsCollectionViewLayoutInvalidationContext {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCollectionViewFlowLayoutInvalidationContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionViewFlowLayoutInvalidationContext> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionViewFlowLayoutInvalidationContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCollectionViewFlowLayoutInvalidationContext {
    /// `AppKit.NSCollectionViewFlowLayoutInvalidationContext.invalidateFlowLayoutDelegateMetrics`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "invalidateFlowLayoutDelegateMetrics")
    )]
    pub fn invalidate_flow_layout_delegate_metrics(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewFlowLayoutInvalidationContext.invalidateFlowLayoutDelegateMetrics`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "invalidateFlowLayoutDelegateMetrics", set)
    )]
    pub fn set_invalidate_flow_layout_delegate_metrics(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewFlowLayoutInvalidationContext.invalidateFlowLayoutAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "invalidateFlowLayoutAttributes")
    )]
    pub fn invalidate_flow_layout_attributes(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewFlowLayoutInvalidationContext.invalidateFlowLayoutAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "invalidateFlowLayoutAttributes", set)
    )]
    pub fn set_invalidate_flow_layout_attributes(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewFlowLayoutInvalidationContext.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsCollectionViewFlowLayoutInvalidationContext {
        main.never()
    }
}

/// `AppKit.NSCollectionViewGridLayout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionViewGridLayout", main_actor)
)]
pub struct NsCollectionViewGridLayout {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionViewGridLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionViewGridLayout {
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

    /// The value, where `object` is a `AppKit.NSCollectionViewGridLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionViewGridLayout> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionViewGridLayout) -> bool {
        let _ = other;
        match self.absent {}
    }
}
