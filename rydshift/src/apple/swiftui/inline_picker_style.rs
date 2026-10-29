// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.InlinePickerStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.InlinePickerStyle")
)]
pub struct InlinePickerStyle {
    pub(crate) absent: Absent,
}

impl Clone for InlinePickerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl InlinePickerStyle {
    /// `SwiftUI.InlinePickerStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> InlinePickerStyle {
        platform.never()
    }
}

/// `SwiftUI.InsetGroupedListStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.InsetGroupedListStyle",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct InsetGroupedListStyle {
    pub(crate) absent: Absent,
}

impl Clone for InsetGroupedListStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl InsetGroupedListStyle {
    /// `SwiftUI.InsetGroupedListStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> InsetGroupedListStyle {
        platform.never()
    }
}

/// `SwiftUI.InsetListStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.InsetListStyle"))]
pub struct InsetListStyle {
    pub(crate) absent: Absent,
}

impl Clone for InsetListStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl InsetListStyle {
    /// `SwiftUI.InsetListStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> InsetListStyle {
        platform.never()
    }
}

/// `SwiftUI.InsetTableStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.InsetTableStyle"))]
pub struct InsetTableStyle {
    pub(crate) absent: Absent,
}

impl Clone for InsetTableStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl InsetTableStyle {
    /// `SwiftUI.InsetTableStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> InsetTableStyle {
        platform.never()
    }

    /// `SwiftUI.InsetTableStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(&self, main: MainThread, configuration: &TableStyleConfiguration) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.InspectorCommands`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.InspectorCommands")
)]
pub struct InspectorCommands {
    pub(crate) absent: Absent,
}

impl Clone for InspectorCommands {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.InspectorCommands` to `SwiftUI.Commands`.
impl Commands for InspectorCommands {
    fn body(&self, main: MainThread) -> impl Commands {
        let _ = self.absent;
        main.never::<SomeCommands>()
    }
}

impl InspectorCommands {
    /// `SwiftUI.InspectorCommands.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> InspectorCommands {
        platform.never()
    }
}

/// `SwiftUI.InterfaceOrientation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.InterfaceOrientation")
)]
pub struct InterfaceOrientation {
    pub(crate) absent: Absent,
}

impl Clone for InterfaceOrientation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl InterfaceOrientation {
    /// `SwiftUI.InterfaceOrientation.allCases`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "allCases"))]
    pub fn all_cases(platform: Platform) -> Vec<InterfaceOrientation> {
        platform.never()
    }

    /// `SwiftUI.InterfaceOrientation.id`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "id"))]
    pub fn id(&self) -> String {
        match self.absent {}
    }

    /// `SwiftUI.InterfaceOrientation.portrait`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "portrait"))]
    pub fn portrait(platform: Platform) -> InterfaceOrientation {
        platform.never()
    }

    /// `SwiftUI.InterfaceOrientation.portraitUpsideDown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "portraitUpsideDown"))]
    pub fn portrait_upside_down(platform: Platform) -> InterfaceOrientation {
        platform.never()
    }

    /// `SwiftUI.InterfaceOrientation.landscapeLeft`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "landscapeLeft"))]
    pub fn landscape_left(platform: Platform) -> InterfaceOrientation {
        platform.never()
    }

    /// `SwiftUI.InterfaceOrientation.landscapeRight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "landscapeRight"))]
    pub fn landscape_right(platform: Platform) -> InterfaceOrientation {
        platform.never()
    }
}

/// `SwiftUI.ItemProviderTableRowModifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ItemProviderTableRowModifier")
)]
pub struct ItemProviderTableRowModifier {
    pub(crate) absent: Absent,
}

impl Clone for ItemProviderTableRowModifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
