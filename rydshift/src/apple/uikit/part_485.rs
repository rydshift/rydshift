// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiWindowSceneGeometryPreferencesMac {
    /// `UIKit.UIWindowScene.GeometryPreferences.Mac.systemFrame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "systemFrame"))]
    pub fn system_frame(&self) -> Option<CgRect> {
        match self.absent {}
    }

    /// Sets `UIKit.UIWindowScene.GeometryPreferences.Mac.systemFrame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "systemFrame", set))]
    pub fn set_system_frame(&self, value: Option<CgRect>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIWindowScene.GeometryPreferences.Mac.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiWindowSceneGeometryPreferencesMac {
        main.never()
    }

    /// `UIKit.UIWindowScene.GeometryPreferences.Mac.init(systemFrame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(systemFrame:)"))]
    pub fn with_system_frame(
        main: MainThread,
        system_frame: CgRect,
    ) -> UiWindowSceneGeometryPreferencesMac {
        let _ = system_frame;
        main.never()
    }
}

/// `UIKit.UIWindowSceneProminentPlacement`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIWindowSceneProminentPlacement")
)]
pub struct UiWindowSceneProminentPlacement {
    pub(crate) absent: Absent,
}

impl Clone for UiWindowSceneProminentPlacement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiWindowSceneProminentPlacement {
    /// `UIKit.UIWindowSceneProminentPlacement.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiWindowSceneProminentPlacement {
        platform.never()
    }

    /// `UIKit.UIWindowSceneProminentPlacement.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `UIKit.UIWindowSceneStandardPlacement`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIWindowSceneStandardPlacement")
)]
pub struct UiWindowSceneStandardPlacement {
    pub(crate) absent: Absent,
}

impl Clone for UiWindowSceneStandardPlacement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiWindowSceneStandardPlacement {
    /// `UIKit.UIWindowSceneStandardPlacement.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiWindowSceneStandardPlacement {
        platform.never()
    }

    /// `UIKit.UIWindowSceneStandardPlacement.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `UIKit.UIWritingToolsBehavior`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIWritingToolsBehavior"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiWritingToolsBehavior(pub isize);

impl UiWritingToolsBehavior {
    /// `UIKit.UIWritingToolsBehavior.none`.
    pub const NONE: UiWritingToolsBehavior = UiWritingToolsBehavior(-1);

    /// `UIKit.UIWritingToolsBehavior.default`.
    pub const DEFAULT: UiWritingToolsBehavior = UiWritingToolsBehavior(0);

    /// `UIKit.UIWritingToolsBehavior.complete`.
    pub const COMPLETE: UiWritingToolsBehavior = UiWritingToolsBehavior(1);

    /// `UIKit.UIWritingToolsBehavior.limited`.
    pub const LIMITED: UiWritingToolsBehavior = UiWritingToolsBehavior(2);
}

/// `UIKit.UIWritingToolsResultOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIWritingToolsResultOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiWritingToolsResultOptions(pub usize);

impl std::ops::BitOr for UiWritingToolsResultOptions {
    type Output = UiWritingToolsResultOptions;

    fn bitor(self, other: UiWritingToolsResultOptions) -> UiWritingToolsResultOptions {
        UiWritingToolsResultOptions(self.0 | other.0)
    }
}

impl UiWritingToolsResultOptions {
    /// `UIKit.UIWritingToolsResultOptions.plainText`.
    pub const PLAIN_TEXT: UiWritingToolsResultOptions = UiWritingToolsResultOptions(1);

    /// `UIKit.UIWritingToolsResultOptions.richText`.
    pub const RICH_TEXT: UiWritingToolsResultOptions = UiWritingToolsResultOptions(2);

    /// `UIKit.UIWritingToolsResultOptions.list`.
    pub const LIST: UiWritingToolsResultOptions = UiWritingToolsResultOptions(4);

    /// `UIKit.UIWritingToolsResultOptions.table`.
    pub const TABLE: UiWritingToolsResultOptions = UiWritingToolsResultOptions(8);

    /// `UIKit.UIWritingToolsResultOptions.presentationIntent`.
    pub const PRESENTATION_INTENT: UiWritingToolsResultOptions = UiWritingToolsResultOptions(16);
}

/// `UIKit.UIHDRHeadroomUsageLimit`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIHDRHeadroomUsageLimit"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UihdrHeadroomUsageLimit(pub isize);

impl UihdrHeadroomUsageLimit {
    /// `UIKit.UIHDRHeadroomUsageLimit.unspecified`.
    pub const UNSPECIFIED: UihdrHeadroomUsageLimit = UihdrHeadroomUsageLimit(-1);

    /// `UIKit.UIHDRHeadroomUsageLimit.active`.
    pub const ACTIVE: UihdrHeadroomUsageLimit = UihdrHeadroomUsageLimit(0);

    /// `UIKit.UIHDRHeadroomUsageLimit.inactive`.
    pub const INACTIVE: UihdrHeadroomUsageLimit = UihdrHeadroomUsageLimit(1);
}

/// `UIKit.UINSToolbarItemPresentationSize`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UINSToolbarItemPresentationSize")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UinsToolbarItemPresentationSize(pub isize);

impl UinsToolbarItemPresentationSize {
    /// `UIKit.UINSToolbarItemPresentationSize.unspecified`.
    pub const UNSPECIFIED: UinsToolbarItemPresentationSize = UinsToolbarItemPresentationSize(-1);

    /// `UIKit.UINSToolbarItemPresentationSize.regular`.
    pub const REGULAR: UinsToolbarItemPresentationSize = UinsToolbarItemPresentationSize(0);

    /// `UIKit.UINSToolbarItemPresentationSize.small`.
    pub const SMALL: UinsToolbarItemPresentationSize = UinsToolbarItemPresentationSize(1);

    /// `UIKit.UINSToolbarItemPresentationSize.large`.
    pub const LARGE: UinsToolbarItemPresentationSize = UinsToolbarItemPresentationSize(3);
}

impl CgRect {
    /// `CoreFoundation.CGRect.inset(by:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "inset(by:)", module = "UIKit")
    )]
    pub fn inset(&self, platform: Platform, insets: UiEdgeInsets) -> CgRect {
        let _ = insets;
        platform.never()
    }
}

impl IndexPath {
    /// `Foundation.IndexPath.init(row:section:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(row:section:)", module = "UIKit")
    )]
    pub fn with_row_section(platform: Platform, row: isize, section: isize) -> IndexPath {
        let _ = (row, section);
        platform.never()
    }

    /// `Foundation.IndexPath.row`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "row", module = "UIKit"))]
    pub fn row(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.IndexPath.row`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "row", set, module = "UIKit")
    )]
    pub fn set_row(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }
}
