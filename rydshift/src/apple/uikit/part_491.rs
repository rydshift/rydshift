// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCoder {
    /// `Foundation.NSCoder.string(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "string(for:)", module = "UIKit")
    )]
    pub fn string_for_ui_offset(platform: Platform, offset: UiOffset) -> String {
        let _ = offset;
        platform.never()
    }

    /// `Foundation.NSCoder.cgPoint(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "cgPoint(for:)", module = "UIKit")
    )]
    pub fn cg_point(platform: Platform, string: &str) -> CgPoint {
        let _ = string;
        platform.never()
    }

    /// `Foundation.NSCoder.cgVector(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "cgVector(for:)", module = "UIKit")
    )]
    pub fn cg_vector(platform: Platform, string: &str) -> CgVector {
        let _ = string;
        platform.never()
    }

    /// `Foundation.NSCoder.cgSize(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "cgSize(for:)", module = "UIKit")
    )]
    pub fn cg_size(platform: Platform, string: &str) -> CgSize {
        let _ = string;
        platform.never()
    }

    /// `Foundation.NSCoder.cgRect(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "cgRect(for:)", module = "UIKit")
    )]
    pub fn cg_rect(platform: Platform, string: &str) -> CgRect {
        let _ = string;
        platform.never()
    }

    /// `Foundation.NSCoder.cgAffineTransform(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "cgAffineTransform(for:)", module = "UIKit")
    )]
    pub fn cg_affine_transform(platform: Platform, string: &str) -> CgAffineTransform {
        let _ = string;
        platform.never()
    }

    /// `Foundation.NSCoder.uiEdgeInsets(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "uiEdgeInsets(for:)", module = "UIKit")
    )]
    pub fn ui_edge_insets(platform: Platform, string: &str) -> UiEdgeInsets {
        let _ = string;
        platform.never()
    }

    /// `Foundation.NSCoder.nsDirectionalEdgeInsets(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "nsDirectionalEdgeInsets(for:)", module = "UIKit")
    )]
    pub fn ns_directional_edge_insets(platform: Platform, string: &str) -> NsDirectionalEdgeInsets {
        let _ = string;
        platform.never()
    }

    /// `Foundation.NSCoder.uiOffset(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "uiOffset(for:)", module = "UIKit")
    )]
    pub fn ui_offset(platform: Platform, string: &str) -> UiOffset {
        let _ = string;
        platform.never()
    }
}

impl NsDecimalNumber {
    /// `Foundation.NSDecimalNumber.init(cgPoint:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cgPoint:)"))]
    pub fn with_cg_point(platform: Platform, point: CgPoint) -> NsDecimalNumber {
        let _ = point;
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.init(cgVector:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cgVector:)"))]
    pub fn with_cg_vector(platform: Platform, vector: CgVector) -> NsDecimalNumber {
        let _ = vector;
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.init(cgSize:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cgSize:)"))]
    pub fn with_cg_size(platform: Platform, size: CgSize) -> NsDecimalNumber {
        let _ = size;
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.init(cgRect:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cgRect:)"))]
    pub fn with_cg_rect(platform: Platform, rect: CgRect) -> NsDecimalNumber {
        let _ = rect;
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.init(cgAffineTransform:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cgAffineTransform:)"))]
    pub fn with_cg_affine_transform(
        platform: Platform,
        transform: CgAffineTransform,
    ) -> NsDecimalNumber {
        let _ = transform;
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.init(uiEdgeInsets:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(uiEdgeInsets:)"))]
    pub fn with_ui_edge_insets(platform: Platform, insets: UiEdgeInsets) -> NsDecimalNumber {
        let _ = insets;
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.init(directionalEdgeInsets:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(directionalEdgeInsets:)"))]
    pub fn with_directional_edge_insets(
        platform: Platform,
        insets: NsDirectionalEdgeInsets,
    ) -> NsDecimalNumber {
        let _ = insets;
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.init(uiOffset:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(uiOffset:)"))]
    pub fn with_ui_offset(platform: Platform, insets: UiOffset) -> NsDecimalNumber {
        let _ = insets;
        platform.never()
    }
}

impl NsIndexPath {
    /// `Foundation.NSIndexPath.init(row:section:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(row:section:)", module = "UIKit")
    )]
    pub fn with_row_section(platform: Platform, row: isize, section: isize) -> NsIndexPath {
        let _ = (row, section);
        platform.never()
    }

    /// `Foundation.NSIndexPath.init(item:section:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(item:section:)", module = "UIKit")
    )]
    pub fn with_item_section(platform: Platform, item: isize, section: isize) -> NsIndexPath {
        let _ = (item, section);
        platform.never()
    }

    /// `Foundation.NSIndexPath.row`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "row", module = "UIKit"))]
    pub fn row(&self) -> isize {
        match self.absent {}
    }
}
