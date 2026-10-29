// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl ToolbarLabelStyle {
    /// `SwiftUI.ToolbarLabelStyle.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> ToolbarLabelStyle {
        platform.never()
    }

    /// `SwiftUI.ToolbarLabelStyle.titleAndIcon`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "titleAndIcon", available = "macOS 15.0")
    )]
    pub fn title_and_icon(platform: Platform) -> ToolbarLabelStyle {
        platform.never()
    }

    /// `SwiftUI.ToolbarLabelStyle.iconOnly`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "iconOnly", available = "macOS 15.0")
    )]
    pub fn icon_only(platform: Platform) -> ToolbarLabelStyle {
        platform.never()
    }

    /// `SwiftUI.ToolbarLabelStyle.titleOnly`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "titleOnly", available = "macOS 15.0")
    )]
    pub fn title_only(platform: Platform) -> ToolbarLabelStyle {
        platform.never()
    }
}

/// `SwiftUI.ToolbarPlacement`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ToolbarPlacement"))]
pub struct ToolbarPlacement {
    pub(crate) absent: Absent,
}

impl Clone for ToolbarPlacement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ToolbarPlacement {
    /// `SwiftUI.ToolbarPlacement.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> ToolbarPlacement {
        platform.never()
    }

    /// `SwiftUI.ToolbarPlacement.windowToolbar`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "windowToolbar", available = "macOS 15.0")
    )]
    pub fn window_toolbar(platform: Platform) -> ToolbarPlacement {
        platform.never()
    }

    /// `SwiftUI.ToolbarPlacement.bottomBar`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "bottomBar",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn bottom_bar(platform: Platform) -> ToolbarPlacement {
        platform.never()
    }

    /// `SwiftUI.ToolbarPlacement.navigationBar`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "navigationBar",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn navigation_bar(platform: Platform) -> ToolbarPlacement {
        platform.never()
    }

    /// `SwiftUI.ToolbarPlacement.tabBar`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "tabBar", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn tab_bar(platform: Platform) -> ToolbarPlacement {
        platform.never()
    }
}

/// `SwiftUI.ToolbarRole`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ToolbarRole"))]
pub struct ToolbarRole {
    pub(crate) absent: Absent,
}

impl Clone for ToolbarRole {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ToolbarRole {
    /// `SwiftUI.ToolbarRole.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> ToolbarRole {
        platform.never()
    }

    /// `SwiftUI.ToolbarRole.editor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "editor"))]
    pub fn editor(platform: Platform) -> ToolbarRole {
        platform.never()
    }

    /// `SwiftUI.ToolbarRole.navigationStack`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "navigationStack",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn navigation_stack(platform: Platform) -> ToolbarRole {
        platform.never()
    }

    /// `SwiftUI.ToolbarRole.browser`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "browser",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn browser(platform: Platform) -> ToolbarRole {
        platform.never()
    }
}

/// `SwiftUI.ToolbarTitleDisplayMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ToolbarTitleDisplayMode")
)]
pub struct ToolbarTitleDisplayMode {
    pub(crate) absent: Absent,
}

impl Clone for ToolbarTitleDisplayMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ToolbarTitleDisplayMode {
    /// `SwiftUI.ToolbarTitleDisplayMode.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> ToolbarTitleDisplayMode {
        platform.never()
    }

    /// `SwiftUI.ToolbarTitleDisplayMode.inlineLarge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inlineLarge"))]
    pub fn inline_large(platform: Platform) -> ToolbarTitleDisplayMode {
        platform.never()
    }

    /// `SwiftUI.ToolbarTitleDisplayMode.inline`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inline"))]
    pub fn inline(platform: Platform) -> ToolbarTitleDisplayMode {
        platform.never()
    }

    /// `SwiftUI.ToolbarTitleDisplayMode.large`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "large", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn large(platform: Platform) -> ToolbarTitleDisplayMode {
        platform.never()
    }
}

/// `SwiftUI.ToolbarTitleMenu`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ToolbarTitleMenu"))]
pub struct ToolbarTitleMenu<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for ToolbarTitleMenu<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.ToolbarTitleMenu` to `SwiftUI.ToolbarContent`.
impl<Content: View> ToolbarContent for ToolbarTitleMenu<Content> {
    fn body(&self, main: MainThread) -> impl ToolbarContent {
        let _ = (self.absent, self.content);
        main.never::<SomeToolbarContent>()
    }
}
