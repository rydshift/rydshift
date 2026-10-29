// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl OpenWindowActionSharingBehavior {
    /// `SwiftUI.OpenWindowAction.SharingBehavior.requested`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "requested", main_actor, available = "macOS 15.0")
    )]
    pub fn requested(main: MainThread) -> OpenWindowActionSharingBehavior {
        main.never()
    }

    /// `SwiftUI.OpenWindowAction.SharingBehavior.required`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "required", main_actor, available = "macOS 15.0")
    )]
    pub fn required(main: MainThread) -> OpenWindowActionSharingBehavior {
        main.never()
    }
}

/// `SwiftUI.OutlineSubgroupChildren`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.OutlineSubgroupChildren")
)]
pub struct OutlineSubgroupChildren {
    pub(crate) absent: Absent,
}

impl Clone for OutlineSubgroupChildren {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.OutlineSubgroupChildren` to `SwiftUI.View`.
impl View for OutlineSubgroupChildren {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

/// `SwiftUI.PageIndexViewStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.PageIndexViewStyle",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct PageIndexViewStyle {
    pub(crate) absent: Absent,
}

impl Clone for PageIndexViewStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PageIndexViewStyle {
    /// `SwiftUI.PageIndexViewStyle.init(backgroundDisplayMode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(backgroundDisplayMode:)",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn with_background_display_mode(
        platform: Platform,
        background_display_mode: &PageIndexViewStyleBackgroundDisplayMode,
    ) -> PageIndexViewStyle {
        let _ = background_display_mode;
        platform.never()
    }
}

/// `SwiftUI.PageIndexViewStyle.BackgroundDisplayMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.PageIndexViewStyle.BackgroundDisplayMode",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct PageIndexViewStyleBackgroundDisplayMode {
    pub(crate) absent: Absent,
}

impl Clone for PageIndexViewStyleBackgroundDisplayMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PageIndexViewStyleBackgroundDisplayMode {
    /// `SwiftUI.PageIndexViewStyle.BackgroundDisplayMode.automatic`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "automatic",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn automatic(platform: Platform) -> PageIndexViewStyleBackgroundDisplayMode {
        platform.never()
    }

    /// `SwiftUI.PageIndexViewStyle.BackgroundDisplayMode.interactive`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "interactive",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn interactive(platform: Platform) -> PageIndexViewStyleBackgroundDisplayMode {
        platform.never()
    }

    /// `SwiftUI.PageIndexViewStyle.BackgroundDisplayMode.always`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "always", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn always(platform: Platform) -> PageIndexViewStyleBackgroundDisplayMode {
        platform.never()
    }

    /// `SwiftUI.PageIndexViewStyle.BackgroundDisplayMode.never`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "never", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn never_(platform: Platform) -> PageIndexViewStyleBackgroundDisplayMode {
        platform.never()
    }
}

/// `SwiftUI.PagePresentationSizing`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.PagePresentationSizing")
)]
pub struct PagePresentationSizing {
    pub(crate) absent: Absent,
}

impl Clone for PagePresentationSizing {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PagePresentationSizing {
    /// `SwiftUI.PagePresentationSizing.proposedSize(for:context:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "proposedSize(for:context:)"))]
    pub fn proposed_size(
        &self,
        root: &PresentationSizingRoot,
        context: &PresentationSizingContext,
    ) -> ProposedViewSize {
        let _ = (root, context);
        match self.absent {}
    }
}

/// `SwiftUI.PageTabViewStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.PageTabViewStyle",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct PageTabViewStyle {
    pub(crate) absent: Absent,
}

impl Clone for PageTabViewStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PageTabViewStyle {
    /// `SwiftUI.PageTabViewStyle.init(indexDisplayMode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(indexDisplayMode:)",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn with_index_display_mode(
        platform: Platform,
        index_display_mode: &PageTabViewStyleIndexDisplayMode,
    ) -> PageTabViewStyle {
        let _ = index_display_mode;
        platform.never()
    }
}

/// `SwiftUI.PageTabViewStyle.IndexDisplayMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.PageTabViewStyle.IndexDisplayMode",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct PageTabViewStyleIndexDisplayMode {
    pub(crate) absent: Absent,
}

impl Clone for PageTabViewStyleIndexDisplayMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
