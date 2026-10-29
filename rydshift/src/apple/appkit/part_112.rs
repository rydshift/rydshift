// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCollectionLayoutEdgeSpacing {
    /// `AppKit.NSCollectionLayoutEdgeSpacing.init(leading:top:trailing:bottom:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(leading:top:trailing:bottom:)")
    )]
    pub fn with_leading_top_trailing_bottom(
        main: MainThread,
        leading: Option<&NsCollectionLayoutSpacing>,
        top: Option<&NsCollectionLayoutSpacing>,
        trailing: Option<&NsCollectionLayoutSpacing>,
        bottom: Option<&NsCollectionLayoutSpacing>,
    ) -> NsCollectionLayoutEdgeSpacing {
        let _ = (leading, top, trailing, bottom);
        main.never()
    }

    /// `AppKit.NSCollectionLayoutEdgeSpacing.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leading"))]
    pub fn leading(&self) -> Option<NsCollectionLayoutSpacing> {
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutEdgeSpacing.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "top"))]
    pub fn top(&self) -> Option<NsCollectionLayoutSpacing> {
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutEdgeSpacing.trailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trailing"))]
    pub fn trailing(&self) -> Option<NsCollectionLayoutSpacing> {
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutEdgeSpacing.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottom"))]
    pub fn bottom(&self) -> Option<NsCollectionLayoutSpacing> {
        match self.absent {}
    }
}

/// `any AppKit.NSCollectionLayoutEnvironment`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSCollectionLayoutEnvironment", main_actor)
)]
pub struct AnyNsCollectionLayoutEnvironment {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyNsCollectionLayoutEnvironment {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyNsCollectionLayoutEnvironment {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsCollectionLayoutEnvironment) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSCollectionLayoutGroup`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionLayoutGroup", main_actor)
)]
pub struct NsCollectionLayoutGroup {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionLayoutGroup {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionLayoutGroup {
    /// The value as a `AppKit.NSCollectionLayoutItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_collection_layout_item(&self) -> NsCollectionLayoutItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCollectionLayoutGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionLayoutGroup> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionLayoutGroup) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCollectionLayoutGroup {
    /// `AppKit.NSCollectionLayoutGroup.horizontal(layoutSize:subitem:count:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "horizontal(layoutSize:subitem:count:)")
    )]
    pub fn horizontal_layout_size_subitem_count(
        main: MainThread,
        layout_size: &NsCollectionLayoutSize,
        subitem: &NsCollectionLayoutItem,
        count: isize,
    ) -> NsCollectionLayoutGroup {
        let _ = (layout_size, subitem, count);
        main.never()
    }

    /// `AppKit.NSCollectionLayoutGroup.horizontal(layoutSize:subitems:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "horizontal(layoutSize:subitems:)")
    )]
    pub fn horizontal_layout_size_subitems(
        main: MainThread,
        layout_size: &NsCollectionLayoutSize,
        subitems: &[&NsCollectionLayoutItem],
    ) -> NsCollectionLayoutGroup {
        let _ = (layout_size, subitems);
        main.never()
    }

    /// `AppKit.NSCollectionLayoutGroup.vertical(layoutSize:subitem:count:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "vertical(layoutSize:subitem:count:)")
    )]
    pub fn vertical_layout_size_subitem_count(
        main: MainThread,
        layout_size: &NsCollectionLayoutSize,
        subitem: &NsCollectionLayoutItem,
        count: isize,
    ) -> NsCollectionLayoutGroup {
        let _ = (layout_size, subitem, count);
        main.never()
    }

    /// `AppKit.NSCollectionLayoutGroup.vertical(layoutSize:subitems:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "vertical(layoutSize:subitems:)")
    )]
    pub fn vertical_layout_size_subitems(
        main: MainThread,
        layout_size: &NsCollectionLayoutSize,
        subitems: &[&NsCollectionLayoutItem],
    ) -> NsCollectionLayoutGroup {
        let _ = (layout_size, subitems);
        main.never()
    }

    /// `AppKit.NSCollectionLayoutGroup.supplementaryItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supplementaryItems"))]
    pub fn supplementary_items(&self) -> Vec<NsCollectionLayoutSupplementaryItem> {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionLayoutGroup.supplementaryItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supplementaryItems", set))]
    pub fn set_supplementary_items(&self, value: &[&NsCollectionLayoutSupplementaryItem]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutGroup.interItemSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interItemSpacing"))]
    pub fn inter_item_spacing(&self) -> Option<NsCollectionLayoutSpacing> {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionLayoutGroup.interItemSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interItemSpacing", set))]
    pub fn set_inter_item_spacing(&self, value: Option<&NsCollectionLayoutSpacing>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutGroup.subitems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subitems"))]
    pub fn subitems(&self) -> Vec<NsCollectionLayoutItem> {
        match self.absent {}
    }

    /// `AppKit.NSCollectionLayoutGroup.visualDescription()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "visualDescription()"))]
    pub fn visual_description(&self) -> String {
        match self.absent {}
    }
}
