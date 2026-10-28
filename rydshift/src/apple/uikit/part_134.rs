// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionViewLayoutAttributes {
    /// `UIKit.UICollectionViewLayoutAttributes.frame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frame"))]
    pub fn frame(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewLayoutAttributes.frame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frame", set))]
    pub fn set_frame(&self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayoutAttributes.center`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "center"))]
    pub fn center(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewLayoutAttributes.center`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "center", set))]
    pub fn set_center(&self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayoutAttributes.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "size"))]
    pub fn size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewLayoutAttributes.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "size", set))]
    pub fn set_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayoutAttributes.bounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounds"))]
    pub fn bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewLayoutAttributes.bounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounds", set))]
    pub fn set_bounds(&self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayoutAttributes.transform`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transform"))]
    pub fn transform(&self) -> CgAffineTransform {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewLayoutAttributes.transform`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transform", set))]
    pub fn set_transform(&self, value: CgAffineTransform) {
        let _ = value;
        match self.absent {}
    }
}

impl UiCollectionViewLayoutAttributes {
    /// `UIKit.UICollectionViewLayoutAttributes.alpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alpha"))]
    pub fn alpha(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewLayoutAttributes.alpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alpha", set))]
    pub fn set_alpha(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayoutAttributes.zIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "zIndex"))]
    pub fn z_index(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewLayoutAttributes.zIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "zIndex", set))]
    pub fn set_z_index(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayoutAttributes.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewLayoutAttributes.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayoutAttributes.indexPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indexPath"))]
    pub fn index_path(&self) -> IndexPath {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewLayoutAttributes.indexPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indexPath", set))]
    pub fn set_index_path(&self, value: &IndexPath) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayoutAttributes.representedElementCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "representedElementCategory")
    )]
    pub fn represented_element_category(&self) -> UiCollectionViewElementCategory {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayoutAttributes.representedElementKind`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "representedElementKind"))]
    pub fn represented_element_kind(&self) -> Option<String> {
        match self.absent {}
    }
}

impl UiCollectionViewLayoutAttributes {
    /// `UIKit.UICollectionViewLayoutAttributes.init(forCellWith:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forCellWith:)"))]
    pub fn with_for_cell_with(
        main: MainThread,
        index_path: &IndexPath,
    ) -> UiCollectionViewLayoutAttributes {
        let _ = index_path;
        main.never()
    }

    /// `UIKit.UICollectionViewLayoutAttributes.init(forSupplementaryViewOfKind:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(forSupplementaryViewOfKind:with:)")
    )]
    pub fn with_for_supplementary_view_of_kind_with(
        main: MainThread,
        element_kind: &str,
        index_path: &IndexPath,
    ) -> UiCollectionViewLayoutAttributes {
        let _ = (element_kind, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewLayoutAttributes.init(forDecorationViewOfKind:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(forDecorationViewOfKind:with:)")
    )]
    pub fn with_for_decoration_view_of_kind_with(
        main: MainThread,
        decoration_view_kind: &str,
        index_path: &IndexPath,
    ) -> UiCollectionViewLayoutAttributes {
        let _ = (decoration_view_kind, index_path);
        main.never()
    }

    /// `UIKit.UICollectionViewLayoutAttributes.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCollectionViewLayoutAttributes {
        main.never()
    }

    /// `UIKit.UICollectionViewLayoutAttributes.collisionBoundsType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collisionBoundsType"))]
    pub fn collision_bounds_type(&self) -> UiDynamicItemCollisionBoundsType {
        match self.absent {}
    }

    /// `UIKit.UICollectionViewLayoutAttributes.collisionBoundingPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collisionBoundingPath"))]
    pub fn collision_bounding_path(&self) -> UiBezierPath {
        match self.absent {}
    }
}
