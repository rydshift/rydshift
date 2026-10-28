// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIWritingToolsBehavior"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiWritingToolsBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "complete"))]
    Complete,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "limited"))]
    Limited,
}

/// `UIKit.UIWritingToolsResultOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIWritingToolsResultOptions")
)]
pub struct UiWritingToolsResultOptions {
    pub(crate) absent: Absent,
}

impl Clone for UiWritingToolsResultOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiWritingToolsResultOptions {
    /// `UIKit.UIWritingToolsResultOptions.plainText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "plainText"))]
    pub fn plain_text(platform: Platform) -> UiWritingToolsResultOptions {
        platform.never()
    }

    /// `UIKit.UIWritingToolsResultOptions.richText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "richText"))]
    pub fn rich_text(platform: Platform) -> UiWritingToolsResultOptions {
        platform.never()
    }

    /// `UIKit.UIWritingToolsResultOptions.list`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "list"))]
    pub fn list(platform: Platform) -> UiWritingToolsResultOptions {
        platform.never()
    }

    /// `UIKit.UIWritingToolsResultOptions.table`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "table"))]
    pub fn table(platform: Platform) -> UiWritingToolsResultOptions {
        platform.never()
    }

    /// `UIKit.UIWritingToolsResultOptions.presentationIntent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "presentationIntent",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn presentation_intent(
        platform: Platform,
        since: SinceIos26_0Catalyst26_0,
    ) -> UiWritingToolsResultOptions {
        let _ = since;
        platform.never()
    }
}

/// `UIKit.UIHDRHeadroomUsageLimit`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIHDRHeadroomUsageLimit")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UihdrHeadroomUsageLimit {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unspecified"))]
    Unspecified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "active"))]
    Active,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "inactive"))]
    Inactive,
}

/// `UIKit.UINSToolbarItemPresentationSize`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UINSToolbarItemPresentationSize")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UinsToolbarItemPresentationSize {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unspecified"))]
    Unspecified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "regular"))]
    Regular,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "small"))]
    Small,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "large"))]
    Large,
}

impl CgRect {
    /// `CoreFoundation.CGRect.inset(by:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "inset(by:)", module = "UIKit")
    )]
    pub fn inset(&self, platform: Platform, insets: &UiEdgeInsets) -> CgRect {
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
