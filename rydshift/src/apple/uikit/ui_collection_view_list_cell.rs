// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UICollectionViewListCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICollectionViewListCell", main_actor)
)]
pub struct UiCollectionViewListCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCollectionViewListCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCollectionViewListCell {
    /// The value as a `UIKit.UICollectionViewCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_collection_view_cell(&self) -> UiCollectionViewCell {
        match self.absent {}
    }

    /// The value as a `UIKit.UICollectionReusableView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_collection_reusable_view(&self) -> UiCollectionReusableView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICollectionViewListCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCollectionViewListCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCollectionViewListCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCollectionViewListCell {
    /// `UIKit.UICollectionViewListCell.accessories`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessories"))]
    pub fn accessories(&self) -> Vec<UiCellAccessory> {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewListCell.accessories`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessories", set))]
    pub fn set_accessories(&self, value: &[&UiCellAccessory]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewListCell.defaultContentConfiguration()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "defaultContentConfiguration()")
    )]
    pub fn default_content_configuration(&self) -> UiListContentConfiguration {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewListCell.indentationLevel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indentationLevel"))]
    pub fn indentation_level(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewListCell.indentationLevel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indentationLevel", set))]
    pub fn set_indentation_level(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewListCell.indentationWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indentationWidth"))]
    pub fn indentation_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewListCell.indentationWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indentationWidth", set))]
    pub fn set_indentation_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewListCell.indentsAccessories`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indentsAccessories"))]
    pub fn indents_accessories(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewListCell.indentsAccessories`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indentsAccessories", set))]
    pub fn set_indents_accessories(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewListCell.separatorLayoutGuide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "separatorLayoutGuide"))]
    pub fn separator_layout_guide(&self) -> UiLayoutGuide {
        match self.absent {}
    }
}

impl UiCollectionViewListCell {
    /// `UIKit.UICollectionViewListCell.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiCollectionViewListCell {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UICollectionViewListCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiCollectionViewListCell> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UICollectionViewListCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCollectionViewListCell {
        main.never()
    }
}

/// `UIKit.UICollectionViewPlaceholder`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICollectionViewPlaceholder", main_actor)
)]
pub struct UiCollectionViewPlaceholder {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCollectionViewPlaceholder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCollectionViewPlaceholder {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICollectionViewPlaceholder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCollectionViewPlaceholder> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCollectionViewPlaceholder) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCollectionViewPlaceholder {
    /// `UIKit.UICollectionViewPlaceholder.init(insertionIndexPath:reuseIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(insertionIndexPath:reuseIdentifier:)")
    )]
    pub fn with_insertion_index_path_reuse_identifier(
        main: MainThread,
        insertion_index_path: &IndexPath,
        reuse_identifier: &str,
    ) -> UiCollectionViewPlaceholder {
        let _ = (insertion_index_path, reuse_identifier);
        main.never()
    }
}

/// `UIKit.UICollectionView.ReorderingCadence`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UICollectionView.ReorderingCadence")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiCollectionViewReorderingCadence(pub isize);
