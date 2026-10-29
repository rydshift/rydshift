// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl TabBarPlacement {
    /// `SwiftUI.TabBarPlacement.topBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "topBar"))]
    pub fn top_bar(platform: Platform) -> TabBarPlacement {
        platform.never()
    }

    /// `SwiftUI.TabBarPlacement.sidebar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sidebar"))]
    pub fn sidebar(platform: Platform) -> TabBarPlacement {
        platform.never()
    }

    /// `SwiftUI.TabBarPlacement.bottomBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bottomBar"))]
    pub fn bottom_bar(platform: Platform) -> TabBarPlacement {
        platform.never()
    }

    /// `SwiftUI.TabBarPlacement.ornament`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ornament"))]
    pub fn ornament(platform: Platform) -> TabBarPlacement {
        platform.never()
    }

    /// `SwiftUI.TabBarPlacement.pageIndicator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pageIndicator"))]
    pub fn page_indicator(platform: Platform) -> TabBarPlacement {
        platform.never()
    }

    /// `SwiftUI.TabBarPlacement.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.TabCustomizationBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.TabCustomizationBehavior")
)]
pub struct TabCustomizationBehavior {
    pub(crate) absent: Absent,
}

impl Clone for TabCustomizationBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TabCustomizationBehavior {
    /// `SwiftUI.TabCustomizationBehavior.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> TabCustomizationBehavior {
        platform.never()
    }

    /// `SwiftUI.TabCustomizationBehavior.reorderable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "reorderable",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn reorderable(platform: Platform) -> TabCustomizationBehavior {
        platform.never()
    }

    /// `SwiftUI.TabCustomizationBehavior.disabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "disabled",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn disabled(platform: Platform) -> TabCustomizationBehavior {
        platform.never()
    }
}

/// `SwiftUI.TabPlacement`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.TabPlacement"))]
pub struct TabPlacement {
    pub(crate) absent: Absent,
}

impl Clone for TabPlacement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TabPlacement {
    /// `SwiftUI.TabPlacement.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> TabPlacement {
        platform.never()
    }

    /// `SwiftUI.TabPlacement.pinned`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pinned"))]
    pub fn pinned(platform: Platform) -> TabPlacement {
        platform.never()
    }

    /// `SwiftUI.TabPlacement.sidebarOnly`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sidebarOnly"))]
    pub fn sidebar_only(platform: Platform) -> TabPlacement {
        platform.never()
    }

    /// `SwiftUI.TabPlacement.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.TabRole`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.TabRole"))]
pub struct TabRole {
    pub(crate) absent: Absent,
}

impl Clone for TabRole {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TabRole {
    /// `SwiftUI.TabRole.search`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "search"))]
    pub fn search(platform: Platform) -> TabRole {
        platform.never()
    }

    /// `SwiftUI.TabRole.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.TabSection`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.TabSection"))]
pub struct TabSection<Header, Content, Footer, SelectionValue> {
    pub(crate) absent: Absent,
    header: PhantomData<Header>,
    content: PhantomData<Content>,
    footer: PhantomData<Footer>,
    selection_value: PhantomData<SelectionValue>,
}

impl<Header, Content, Footer, SelectionValue> Clone
    for TabSection<Header, Content, Footer, SelectionValue>
{
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.header, self.content, self.footer, self.selection_value);
        match self.absent {}
    }
}

/// `SwiftUI.TabViewCustomization`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.TabViewCustomization")
)]
pub struct TabViewCustomization {
    pub(crate) absent: Absent,
}

impl Clone for TabViewCustomization {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TabViewCustomization {
    /// `SwiftUI.TabViewCustomization.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> TabViewCustomization {
        platform.never()
    }

    /// `SwiftUI.TabViewCustomization.resetVisibility()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resetVisibility()"))]
    pub fn reset_visibility(&mut self) {
        match self.absent {}
    }

    /// `SwiftUI.TabViewCustomization.resetSectionOrder()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resetSectionOrder()"))]
    pub fn reset_section_order(&mut self) {
        match self.absent {}
    }
}
