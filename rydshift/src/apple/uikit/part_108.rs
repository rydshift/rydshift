// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionLayoutListConfiguration {
    /// `UIKit.UICollectionLayoutListConfiguration.footerMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "footerMode"))]
    pub fn footer_mode(&self) -> UiCollectionLayoutListConfigurationFooterMode {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionLayoutListConfiguration.footerMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "footerMode", set))]
    pub fn set_footer_mode(&mut self, value: UiCollectionLayoutListConfigurationFooterMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionLayoutListConfiguration.contentHuggingElements`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentHuggingElements"))]
    pub fn content_hugging_elements(
        &self,
    ) -> UiCollectionLayoutListConfigurationContentHuggingElements {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionLayoutListConfiguration.contentHuggingElements`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentHuggingElements", set)
    )]
    pub fn set_content_hugging_elements(
        &mut self,
        value: &UiCollectionLayoutListConfigurationContentHuggingElements,
    ) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UICollectionLayoutListConfiguration.Appearance`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UICollectionLayoutListConfiguration.Appearance")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiCollectionLayoutListConfigurationAppearance {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "plain"))]
    Plain,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "grouped"))]
    Grouped,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "insetGrouped"))]
    InsetGrouped,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sidebar"))]
    Sidebar,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sidebarPlain"))]
    SidebarPlain,
}

/// `UIKit.UICollectionLayoutListConfiguration.ContentHuggingElements`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "UIKit.UICollectionLayoutListConfiguration.ContentHuggingElements"
    )
)]
pub struct UiCollectionLayoutListConfigurationContentHuggingElements {
    pub(crate) absent: Absent,
}

impl Clone for UiCollectionLayoutListConfigurationContentHuggingElements {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiCollectionLayoutListConfigurationContentHuggingElements {
    /// `UIKit.UICollectionLayoutListConfiguration.ContentHuggingElements.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UICollectionLayoutListConfiguration.ContentHuggingElements.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: isize,
    ) -> UiCollectionLayoutListConfigurationContentHuggingElements {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UICollectionLayoutListConfiguration.ContentHuggingElements.supplementaryHeader`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supplementaryHeader")
    )]
    pub fn supplementary_header(
        platform: Platform,
    ) -> UiCollectionLayoutListConfigurationContentHuggingElements {
        platform.never()
    }
}

/// `UIKit.UICollectionLayoutListConfiguration.FooterMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UICollectionLayoutListConfiguration.FooterMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiCollectionLayoutListConfigurationFooterMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "supplementary"))]
    Supplementary,
}

/// `UIKit.UICollectionLayoutListConfiguration.HeaderMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UICollectionLayoutListConfiguration.HeaderMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiCollectionLayoutListConfigurationHeaderMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "supplementary"))]
    Supplementary,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "firstItemInSection"))]
    FirstItemInSection,
}

/// `UIKit.UICollectionLayoutSectionOrthogonalScrollingBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UICollectionLayoutSectionOrthogonalScrollingBehavior")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiCollectionLayoutSectionOrthogonalScrollingBehavior(pub isize);

impl UiCollectionLayoutSectionOrthogonalScrollingBehavior {
    /// `UIKit.UICollectionLayoutSectionOrthogonalScrollingBehavior.none`.
    pub const NONE: UiCollectionLayoutSectionOrthogonalScrollingBehavior =
        UiCollectionLayoutSectionOrthogonalScrollingBehavior(0);

    /// `UIKit.UICollectionLayoutSectionOrthogonalScrollingBehavior.continuous`.
    pub const CONTINUOUS: UiCollectionLayoutSectionOrthogonalScrollingBehavior =
        UiCollectionLayoutSectionOrthogonalScrollingBehavior(1);

    /// `UIKit.UICollectionLayoutSectionOrthogonalScrollingBehavior.continuousGroupLeadingBoundary`.
    pub const CONTINUOUS_GROUP_LEADING_BOUNDARY:
        UiCollectionLayoutSectionOrthogonalScrollingBehavior =
        UiCollectionLayoutSectionOrthogonalScrollingBehavior(2);

    /// `UIKit.UICollectionLayoutSectionOrthogonalScrollingBehavior.paging`.
    pub const PAGING: UiCollectionLayoutSectionOrthogonalScrollingBehavior =
        UiCollectionLayoutSectionOrthogonalScrollingBehavior(3);

    /// `UIKit.UICollectionLayoutSectionOrthogonalScrollingBehavior.groupPaging`.
    pub const GROUP_PAGING: UiCollectionLayoutSectionOrthogonalScrollingBehavior =
        UiCollectionLayoutSectionOrthogonalScrollingBehavior(4);

    /// `UIKit.UICollectionLayoutSectionOrthogonalScrollingBehavior.groupPagingCentered`.
    pub const GROUP_PAGING_CENTERED: UiCollectionLayoutSectionOrthogonalScrollingBehavior =
        UiCollectionLayoutSectionOrthogonalScrollingBehavior(5);
}

/// `UIKit.UICollectionLayoutSectionOrthogonalScrollingProperties`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "UIKit.UICollectionLayoutSectionOrthogonalScrollingProperties",
        main_actor
    )
)]
pub struct UiCollectionLayoutSectionOrthogonalScrollingProperties {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCollectionLayoutSectionOrthogonalScrollingProperties {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCollectionLayoutSectionOrthogonalScrollingProperties {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICollectionLayoutSectionOrthogonalScrollingProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(
        object: &NsObject,
    ) -> Option<UiCollectionLayoutSectionOrthogonalScrollingProperties> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(
        &self,
        other: &UiCollectionLayoutSectionOrthogonalScrollingProperties,
    ) -> bool {
        let _ = other;
        match self.absent {}
    }
}
