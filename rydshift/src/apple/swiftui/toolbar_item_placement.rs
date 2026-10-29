// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.ToolbarItemPlacement`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ToolbarItemPlacement")
)]
pub struct ToolbarItemPlacement {
    pub(crate) absent: Absent,
}

impl Clone for ToolbarItemPlacement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ToolbarItemPlacement {
    /// `SwiftUI.ToolbarItemPlacement.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> ToolbarItemPlacement {
        platform.never()
    }

    /// `SwiftUI.ToolbarItemPlacement.principal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "principal"))]
    pub fn principal(platform: Platform) -> ToolbarItemPlacement {
        platform.never()
    }

    /// `SwiftUI.ToolbarItemPlacement.navigation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "navigation"))]
    pub fn navigation(platform: Platform) -> ToolbarItemPlacement {
        platform.never()
    }

    /// `SwiftUI.ToolbarItemPlacement.primaryAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "primaryAction"))]
    pub fn primary_action(platform: Platform) -> ToolbarItemPlacement {
        platform.never()
    }

    /// `SwiftUI.ToolbarItemPlacement.secondaryAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "secondaryAction"))]
    pub fn secondary_action(platform: Platform) -> ToolbarItemPlacement {
        platform.never()
    }

    /// `SwiftUI.ToolbarItemPlacement.status`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "status"))]
    pub fn status(platform: Platform) -> ToolbarItemPlacement {
        platform.never()
    }

    /// `SwiftUI.ToolbarItemPlacement.confirmationAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "confirmationAction"))]
    pub fn confirmation_action(platform: Platform) -> ToolbarItemPlacement {
        platform.never()
    }

    /// `SwiftUI.ToolbarItemPlacement.cancellationAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cancellationAction"))]
    pub fn cancellation_action(platform: Platform) -> ToolbarItemPlacement {
        platform.never()
    }

    /// `SwiftUI.ToolbarItemPlacement.destructiveAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "destructiveAction"))]
    pub fn destructive_action(platform: Platform) -> ToolbarItemPlacement {
        platform.never()
    }

    /// `SwiftUI.ToolbarItemPlacement.keyboard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "keyboard"))]
    pub fn keyboard(platform: Platform) -> ToolbarItemPlacement {
        platform.never()
    }
}

impl ToolbarItemPlacement {
    /// `SwiftUI.ToolbarItemPlacement.topBarLeading`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "topBarLeading",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn top_bar_leading(platform: Platform) -> ToolbarItemPlacement {
        platform.never()
    }

    /// `SwiftUI.ToolbarItemPlacement.topBarTrailing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "topBarTrailing",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn top_bar_trailing(platform: Platform) -> ToolbarItemPlacement {
        platform.never()
    }

    /// `SwiftUI.ToolbarItemPlacement.title`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "title", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn title(platform: Platform) -> ToolbarItemPlacement {
        platform.never()
    }

    /// `SwiftUI.ToolbarItemPlacement.largeTitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "largeTitle",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn large_title(
        platform: Platform,
        since: SinceIos26_0Catalyst26_0,
    ) -> ToolbarItemPlacement {
        let _ = since;
        platform.never()
    }

    /// `SwiftUI.ToolbarItemPlacement.bottomBar`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "bottomBar",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn bottom_bar(platform: Platform) -> ToolbarItemPlacement {
        platform.never()
    }

    /// `SwiftUI.ToolbarItemPlacement.subtitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "subtitle",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn subtitle(platform: Platform, since: SinceIos26_0Catalyst26_0) -> ToolbarItemPlacement {
        let _ = since;
        platform.never()
    }

    /// `SwiftUI.ToolbarItemPlacement.largeSubtitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "largeSubtitle",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn large_subtitle(
        platform: Platform,
        since: SinceIos26_0Catalyst26_0,
    ) -> ToolbarItemPlacement {
        let _ = since;
        platform.never()
    }
}

/// `SwiftUI.ToolbarLabelStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ToolbarLabelStyle")
)]
pub struct ToolbarLabelStyle {
    pub(crate) absent: Absent,
}

impl Clone for ToolbarLabelStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
