// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCollectionLayoutGroup {
    /// `UIKit.NSCollectionLayoutGroup.horizontal(layoutSize:repeatingSubitem:count:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "horizontal(layoutSize:repeatingSubitem:count:)")
    )]
    pub fn horizontal_layout_size_repeating_subitem_count(
        main: MainThread,
        layout_size: &NsCollectionLayoutSize,
        subitem: &NsCollectionLayoutItem,
        count: isize,
    ) -> NsCollectionLayoutGroup {
        let _ = (layout_size, subitem, count);
        main.never()
    }

    /// `UIKit.NSCollectionLayoutGroup.horizontal(layoutSize:subitems:)`.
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

    /// `UIKit.NSCollectionLayoutGroup.vertical(layoutSize:repeatingSubitem:count:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "vertical(layoutSize:repeatingSubitem:count:)")
    )]
    pub fn vertical_layout_size_repeating_subitem_count(
        main: MainThread,
        layout_size: &NsCollectionLayoutSize,
        subitem: &NsCollectionLayoutItem,
        count: isize,
    ) -> NsCollectionLayoutGroup {
        let _ = (layout_size, subitem, count);
        main.never()
    }

    /// `UIKit.NSCollectionLayoutGroup.vertical(layoutSize:subitems:)`.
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

    /// `UIKit.NSCollectionLayoutGroup.supplementaryItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supplementaryItems"))]
    pub fn supplementary_items(&self) -> Vec<NsCollectionLayoutSupplementaryItem> {
        match self.absent {}
    }

    /// Sets `UIKit.NSCollectionLayoutGroup.supplementaryItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supplementaryItems", set))]
    pub fn set_supplementary_items(&self, value: &[&NsCollectionLayoutSupplementaryItem]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutGroup.interItemSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interItemSpacing"))]
    pub fn inter_item_spacing(&self) -> Option<NsCollectionLayoutSpacing> {
        match self.absent {}
    }

    /// Sets `UIKit.NSCollectionLayoutGroup.interItemSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interItemSpacing", set))]
    pub fn set_inter_item_spacing(&self, value: Option<&NsCollectionLayoutSpacing>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutGroup.subitems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subitems"))]
    pub fn subitems(&self) -> Vec<NsCollectionLayoutItem> {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutGroup.visualDescription()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "visualDescription()"))]
    pub fn visual_description(&self) -> String {
        match self.absent {}
    }
}

impl NsCollectionLayoutGroup {
    /// `UIKit.NSCollectionLayoutGroup.init(layoutSize:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(layoutSize:)"))]
    pub fn with_layout_size(
        main: MainThread,
        layout_size: &NsCollectionLayoutSize,
    ) -> NsCollectionLayoutGroup {
        let _ = layout_size;
        main.never()
    }

    /// `UIKit.NSCollectionLayoutGroup.init(layoutSize:supplementaryItems:)`.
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

    /// `UIKit.NSCollectionLayoutGroup.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsCollectionLayoutGroup {
        main.never()
    }
}

/// `UIKit.NSCollectionLayoutGroupCustomItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.NSCollectionLayoutGroupCustomItem", main_actor)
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

    /// The value, where `object` is a `UIKit.NSCollectionLayoutGroupCustomItem`.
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
    /// `UIKit.NSCollectionLayoutGroupCustomItem.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> NsCollectionLayoutGroupCustomItem {
        let _ = frame;
        main.never()
    }

    /// `UIKit.NSCollectionLayoutGroupCustomItem.init(frame:zIndex:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:zIndex:)"))]
    pub fn with_frame_z_index(
        main: MainThread,
        frame: CgRect,
        z_index: isize,
    ) -> NsCollectionLayoutGroupCustomItem {
        let _ = (frame, z_index);
        main.never()
    }

    /// `UIKit.NSCollectionLayoutGroupCustomItem.frame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frame"))]
    pub fn frame(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutGroupCustomItem.zIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "zIndex"))]
    pub fn z_index(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutGroupCustomItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsCollectionLayoutGroupCustomItem {
        main.never()
    }
}
