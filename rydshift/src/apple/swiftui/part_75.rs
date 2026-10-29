// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl<Label: View> Link<Label> {
    /// `SwiftUI.Link.init(destination:label:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(destination:label:)", main_actor, builder = "label")
    )]
    pub fn with_destination_label(
        main: MainThread,
        destination: &Url,
        label: Label,
    ) -> Link<Label> {
        let _ = (destination, label);
        main.never()
    }
}

/// `SwiftUI.LinkButtonStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.LinkButtonStyle", available = "macOS 15.0")
)]
pub struct LinkButtonStyle {
    pub(crate) absent: Absent,
}

impl Clone for LinkButtonStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LinkButtonStyle {
    /// `SwiftUI.LinkButtonStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> LinkButtonStyle {
        platform.never()
    }

    /// `SwiftUI.LinkButtonStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "makeBody(configuration:)",
            main_actor,
            available = "macOS 15.0"
        )
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &PrimitiveButtonStyleConfiguration,
    ) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.LinkShapeStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.LinkShapeStyle"))]
pub struct LinkShapeStyle {
    pub(crate) absent: Absent,
}

impl Clone for LinkShapeStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LinkShapeStyle {
    /// `SwiftUI.LinkShapeStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> LinkShapeStyle {
        platform.never()
    }
}

/// `SwiftUI.ListItemTint`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ListItemTint"))]
pub struct ListItemTint {
    pub(crate) absent: Absent,
}

impl Clone for ListItemTint {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ListItemTint {
    /// `SwiftUI.ListItemTint.fixed(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "fixed(_:)"))]
    pub fn fixed(platform: Platform, tint: &Color) -> ListItemTint {
        let _ = tint;
        platform.never()
    }

    /// `SwiftUI.ListItemTint.preferred(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "preferred(_:)"))]
    pub fn preferred(platform: Platform, tint: &Color) -> ListItemTint {
        let _ = tint;
        platform.never()
    }

    /// `SwiftUI.ListItemTint.monochrome`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "monochrome"))]
    pub fn monochrome(platform: Platform) -> ListItemTint {
        platform.never()
    }
}

/// `SwiftUI.ListSectionSpacing`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.ListSectionSpacing",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct ListSectionSpacing {
    pub(crate) absent: Absent,
}

impl Clone for ListSectionSpacing {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ListSectionSpacing {
    /// `SwiftUI.ListSectionSpacing.default`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "default",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn default(platform: Platform) -> ListSectionSpacing {
        platform.never()
    }

    /// `SwiftUI.ListSectionSpacing.compact`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "compact",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn compact(platform: Platform) -> ListSectionSpacing {
        platform.never()
    }

    /// `SwiftUI.ListSectionSpacing.custom(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "custom(_:)",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn custom(platform: Platform, spacing: f64) -> ListSectionSpacing {
        let _ = spacing;
        platform.never()
    }
}

/// `SwiftUI.LocalCoordinateSpace`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.LocalCoordinateSpace")
)]
pub struct LocalCoordinateSpace {
    pub(crate) absent: Absent,
}

impl Clone for LocalCoordinateSpace {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LocalCoordinateSpace {
    /// `SwiftUI.LocalCoordinateSpace.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> LocalCoordinateSpace {
        platform.never()
    }
}

/// `SwiftUI.LocalizedStringKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.LocalizedStringKey")
)]
pub struct LocalizedStringKey {
    pub(crate) absent: Absent,
}

impl Clone for LocalizedStringKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
