// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
    pub fn with_ui_edge_insets(platform: Platform, insets: &UiEdgeInsets) -> NsDecimalNumber {
        let _ = insets;
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.init(directionalEdgeInsets:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(directionalEdgeInsets:)"))]
    pub fn with_directional_edge_insets(
        platform: Platform,
        insets: &NsDirectionalEdgeInsets,
    ) -> NsDecimalNumber {
        let _ = insets;
        platform.never()
    }

    /// `Foundation.NSDecimalNumber.init(uiOffset:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(uiOffset:)"))]
    pub fn with_ui_offset(platform: Platform, insets: &UiOffset) -> NsDecimalNumber {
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

impl NsItemProvider {
    /// `Foundation.NSItemProvider.teamData`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "teamData", module = "UIKit")
    )]
    pub fn team_data(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// Sets `Foundation.NSItemProvider.teamData`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "teamData", set, module = "UIKit")
    )]
    pub fn set_team_data(&self, value: Option<&[u8]>) {
        let _ = value;
        match self.absent {}
    }

    /// Sets `Foundation.NSItemProvider.preferredPresentationSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredPresentationSize", set, module = "UIKit")
    )]
    pub fn set_preferred_presentation_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSItemProvider.preferredPresentationStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredPresentationStyle", module = "UIKit")
    )]
    pub fn preferred_presentation_style(&self) -> NsItemProviderPreferredPresentationStyle {
        match self.absent {}
    }

    /// Sets `Foundation.NSItemProvider.preferredPresentationStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredPresentationStyle", set, module = "UIKit")
    )]
    pub fn set_preferred_presentation_style(
        &self,
        value: NsItemProviderPreferredPresentationStyle,
    ) {
        let _ = value;
        match self.absent {}
    }
}

impl NsNumber {
    /// `Foundation.NSNumber.init(cgPoint:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cgPoint:)"))]
    pub fn with_cg_point(platform: Platform, point: CgPoint) -> NsNumber {
        let _ = point;
        platform.never()
    }

    /// `Foundation.NSNumber.init(cgVector:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cgVector:)"))]
    pub fn with_cg_vector(platform: Platform, vector: CgVector) -> NsNumber {
        let _ = vector;
        platform.never()
    }

    /// `Foundation.NSNumber.init(cgSize:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cgSize:)"))]
    pub fn with_cg_size(platform: Platform, size: CgSize) -> NsNumber {
        let _ = size;
        platform.never()
    }

    /// `Foundation.NSNumber.init(cgRect:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cgRect:)"))]
    pub fn with_cg_rect(platform: Platform, rect: CgRect) -> NsNumber {
        let _ = rect;
        platform.never()
    }

    /// `Foundation.NSNumber.init(cgAffineTransform:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cgAffineTransform:)"))]
    pub fn with_cg_affine_transform(platform: Platform, transform: CgAffineTransform) -> NsNumber {
        let _ = transform;
        platform.never()
    }

    /// `Foundation.NSNumber.init(uiEdgeInsets:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(uiEdgeInsets:)"))]
    pub fn with_ui_edge_insets(platform: Platform, insets: &UiEdgeInsets) -> NsNumber {
        let _ = insets;
        platform.never()
    }

    /// `Foundation.NSNumber.init(directionalEdgeInsets:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(directionalEdgeInsets:)"))]
    pub fn with_directional_edge_insets(
        platform: Platform,
        insets: &NsDirectionalEdgeInsets,
    ) -> NsNumber {
        let _ = insets;
        platform.never()
    }

    /// `Foundation.NSNumber.init(uiOffset:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(uiOffset:)"))]
    pub fn with_ui_offset(platform: Platform, insets: &UiOffset) -> NsNumber {
        let _ = insets;
        platform.never()
    }
}
