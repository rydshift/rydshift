// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCollectionLayoutGroup {
    /// `AppKit.NSCollectionLayoutGroup.init(layoutSize:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(layoutSize:)"))]
    pub fn with_layout_size(
        main: MainThread,
        layout_size: &NsCollectionLayoutSize,
    ) -> NsCollectionLayoutGroup {
        let _ = layout_size;
        main.never()
    }

    /// `AppKit.NSCollectionLayoutGroup.init(layoutSize:supplementaryItems:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(layoutSize:supplementaryItems:)")
    )]
    pub fn with_layout_size_supplementary_items(
        main: MainThread,
        layout_size: &NsCollectionLayoutSize,
        supplementary_items: &[&NsCollectionLayoutSupplementaryItem],
    ) -> NsCollectionLayoutGroup {
        let _ = (layout_size, supplementary_items);
        main.never()
    }
}

/// `AppKit.NSCollectionLayoutGroupCustomItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionLayoutGroupCustomItem", main_actor)
)]
pub struct NsCollectionLayoutGroupCustomItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionLayoutGroupCustomItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionLayoutGroupCustomItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCollectionLayoutGroupCustomItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionLayoutGroupCustomItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionLayoutGroupCustomItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCollectionLayoutGroupCustomItem {
    /// `AppKit.NSCollectionLayoutGroupCustomItem.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> NsCollectionLayoutGroupCustomItem {
        let _ = frame;
        main.never()
    }

    /// `AppKit.NSCollectionLayoutGroupCustomItem.init(frame:zIndex:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:zIndex:)"))]
    pub fn with_frame_z_index(
        main: MainThread,
        frame: CgRect,
        z_index: isize,
    ) -> NsCollectionLayoutGroupCustomItem {
        let _ = (frame, z_index);
        main.never()
    }

    /// `AppKit.NSCollectionLayoutGroupCustomItem.frame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frame"))]
    pub fn frame(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutGroupCustomItem.zIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "zIndex"))]
    pub fn z_index(&self) -> isize {
        match self.absent {}
    }
}

/// `AppKit.NSCollectionLayoutItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionLayoutItem", main_actor)
)]
pub struct NsCollectionLayoutItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionLayoutItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionLayoutItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCollectionLayoutItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionLayoutItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionLayoutItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCollectionLayoutItem {
    /// `AppKit.NSCollectionLayoutItem.init(layoutSize:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(layoutSize:)"))]
    pub fn with_layout_size(
        main: MainThread,
        layout_size: &NsCollectionLayoutSize,
    ) -> NsCollectionLayoutItem {
        let _ = layout_size;
        main.never()
    }

    /// `AppKit.NSCollectionLayoutItem.init(layoutSize:supplementaryItems:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(layoutSize:supplementaryItems:)")
    )]
    pub fn with_layout_size_supplementary_items(
        main: MainThread,
        layout_size: &NsCollectionLayoutSize,
        supplementary_items: &[&NsCollectionLayoutSupplementaryItem],
    ) -> NsCollectionLayoutItem {
        let _ = (layout_size, supplementary_items);
        main.never()
    }

    /// `AppKit.NSCollectionLayoutItem.contentInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentInsets"))]
    pub fn content_insets(&self) -> NsDirectionalEdgeInsets {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionLayoutItem.contentInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentInsets", set))]
    pub fn set_content_insets(&self, value: NsDirectionalEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutItem.edgeSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "edgeSpacing"))]
    pub fn edge_spacing(&self) -> Option<NsCollectionLayoutEdgeSpacing> {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionLayoutItem.edgeSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "edgeSpacing", set))]
    pub fn set_edge_spacing(&self, value: Option<&NsCollectionLayoutEdgeSpacing>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutItem.layoutSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutSize"))]
    pub fn layout_size(&self) -> NsCollectionLayoutSize {
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutItem.supplementaryItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supplementaryItems"))]
    pub fn supplementary_items(&self) -> Vec<NsCollectionLayoutSupplementaryItem> {
        match self.absent {}
    }
}
