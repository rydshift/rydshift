// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.Color.RGBColorSpace`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.Color.RGBColorSpace"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ColorRgbColorSpace {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sRGB"))]
    SRgb,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sRGBLinear"))]
    SRgbLinear,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "displayP3"))]
    DisplayP3,
}

/// `SwiftUI.ColorScheme`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.ColorScheme"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ColorScheme {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "light"))]
    Light,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "dark"))]
    Dark,
}

/// `SwiftUI.ColorSchemeContrast`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.ColorSchemeContrast"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ColorSchemeContrast {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "standard"))]
    Standard,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "increased"))]
    Increased,
}

/// `SwiftUI.ColumnsFormStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ColumnsFormStyle"))]
pub struct ColumnsFormStyle {
    pub(crate) absent: Absent,
}

impl Clone for ColumnsFormStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ColumnsFormStyle {
    /// `SwiftUI.ColumnsFormStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> ColumnsFormStyle {
        platform.never()
    }

    /// `SwiftUI.ColumnsFormStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(&self, main: MainThread, configuration: &FormStyleConfiguration) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.CommandGroup`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.CommandGroup"))]
pub struct CommandGroup<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for CommandGroup<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.CommandGroup` to `SwiftUI.Commands`.
impl<Content: View> Commands for CommandGroup<Content> {
    fn body(&self, main: MainThread) -> impl Commands {
        let _ = (self.absent, self.content);
        main.never::<SomeCommands>()
    }
}

impl<Content: View> CommandGroup<Content> {
    /// `SwiftUI.CommandGroup.init(before:addition:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(before:addition:)", builder = "addition")
    )]
    pub fn with_before_addition(
        platform: Platform,
        group: &CommandGroupPlacement,
        addition: Content,
    ) -> CommandGroup<Content> {
        let _ = (group, addition);
        platform.never()
    }

    /// `SwiftUI.CommandGroup.init(after:addition:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(after:addition:)", builder = "addition")
    )]
    pub fn with_after_addition(
        platform: Platform,
        group: &CommandGroupPlacement,
        addition: Content,
    ) -> CommandGroup<Content> {
        let _ = (group, addition);
        platform.never()
    }

    /// `SwiftUI.CommandGroup.init(replacing:addition:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(replacing:addition:)", builder = "addition")
    )]
    pub fn with_replacing_addition(
        platform: Platform,
        group: &CommandGroupPlacement,
        addition: Content,
    ) -> CommandGroup<Content> {
        let _ = (group, addition);
        platform.never()
    }
}

/// `SwiftUI.CommandGroupPlacement`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.CommandGroupPlacement")
)]
pub struct CommandGroupPlacement {
    pub(crate) absent: Absent,
}

impl Clone for CommandGroupPlacement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CommandGroupPlacement {
    /// `SwiftUI.CommandGroupPlacement.appInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "appInfo"))]
    pub fn app_info(platform: Platform) -> CommandGroupPlacement {
        platform.never()
    }

    /// `SwiftUI.CommandGroupPlacement.appSettings`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "appSettings"))]
    pub fn app_settings(platform: Platform) -> CommandGroupPlacement {
        platform.never()
    }

    /// `SwiftUI.CommandGroupPlacement.systemServices`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "systemServices"))]
    pub fn system_services(platform: Platform) -> CommandGroupPlacement {
        platform.never()
    }

    /// `SwiftUI.CommandGroupPlacement.appVisibility`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "appVisibility"))]
    pub fn app_visibility(platform: Platform) -> CommandGroupPlacement {
        platform.never()
    }

    /// `SwiftUI.CommandGroupPlacement.appTermination`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "appTermination"))]
    pub fn app_termination(platform: Platform) -> CommandGroupPlacement {
        platform.never()
    }

    /// `SwiftUI.CommandGroupPlacement.newItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "newItem"))]
    pub fn new_item(platform: Platform) -> CommandGroupPlacement {
        platform.never()
    }

    /// `SwiftUI.CommandGroupPlacement.saveItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "saveItem"))]
    pub fn save_item(platform: Platform) -> CommandGroupPlacement {
        platform.never()
    }

    /// `SwiftUI.CommandGroupPlacement.importExport`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "importExport"))]
    pub fn import_export(platform: Platform) -> CommandGroupPlacement {
        platform.never()
    }

    /// `SwiftUI.CommandGroupPlacement.printItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "printItem"))]
    pub fn print_item(platform: Platform) -> CommandGroupPlacement {
        platform.never()
    }

    /// `SwiftUI.CommandGroupPlacement.undoRedo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "undoRedo"))]
    pub fn undo_redo(platform: Platform) -> CommandGroupPlacement {
        platform.never()
    }
}
