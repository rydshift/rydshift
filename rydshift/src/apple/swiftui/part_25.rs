// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CommandGroupPlacement {
    /// `SwiftUI.CommandGroupPlacement.pasteboard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pasteboard"))]
    pub fn pasteboard(platform: Platform) -> CommandGroupPlacement {
        platform.never()
    }

    /// `SwiftUI.CommandGroupPlacement.textEditing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "textEditing"))]
    pub fn text_editing(platform: Platform) -> CommandGroupPlacement {
        platform.never()
    }

    /// `SwiftUI.CommandGroupPlacement.textFormatting`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "textFormatting"))]
    pub fn text_formatting(platform: Platform) -> CommandGroupPlacement {
        platform.never()
    }

    /// `SwiftUI.CommandGroupPlacement.toolbar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "toolbar"))]
    pub fn toolbar(platform: Platform) -> CommandGroupPlacement {
        platform.never()
    }

    /// `SwiftUI.CommandGroupPlacement.sidebar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sidebar"))]
    pub fn sidebar(platform: Platform) -> CommandGroupPlacement {
        platform.never()
    }

    /// `SwiftUI.CommandGroupPlacement.windowSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "windowSize"))]
    pub fn window_size(platform: Platform) -> CommandGroupPlacement {
        platform.never()
    }

    /// `SwiftUI.CommandGroupPlacement.windowList`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "windowList", available = "macOS 15.0")
    )]
    pub fn window_list(platform: Platform) -> CommandGroupPlacement {
        platform.never()
    }

    /// `SwiftUI.CommandGroupPlacement.singleWindowList`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "singleWindowList", available = "macOS 15.0")
    )]
    pub fn single_window_list(platform: Platform) -> CommandGroupPlacement {
        platform.never()
    }

    /// `SwiftUI.CommandGroupPlacement.windowArrangement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "windowArrangement"))]
    pub fn window_arrangement(platform: Platform) -> CommandGroupPlacement {
        platform.never()
    }

    /// `SwiftUI.CommandGroupPlacement.help`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "help"))]
    pub fn help(platform: Platform) -> CommandGroupPlacement {
        platform.never()
    }
}

/// `SwiftUI.CommandMenu`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.CommandMenu"))]
pub struct CommandMenu<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for CommandMenu<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.CommandMenu` to `SwiftUI.Commands`.
impl<Content: View> Commands for CommandMenu<Content> {
    fn body(&self, main: MainThread) -> impl Commands {
        let _ = (self.absent, self.content);
        main.never::<SomeCommands>()
    }
}

impl<Content: View> CommandMenu<Content> {
    /// `SwiftUI.CommandMenu.init(_:content:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(_:content:)", builder = "content")
    )]
    pub fn with_content_localized_string_key(
        platform: Platform,
        name_key: &LocalizedStringKey,
        content: Content,
    ) -> CommandMenu<Content> {
        let _ = (name_key, content);
        platform.never()
    }

    /// `SwiftUI.CommandMenu.init(_:content:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(_:content:)", builder = "content")
    )]
    pub fn with_content_localized_string_resource(
        platform: Platform,
        name: &LocalizedStringResource,
        content: Content,
    ) -> CommandMenu<Content> {
        let _ = (name, content);
        platform.never()
    }

    /// `SwiftUI.CommandMenu.init(_:content:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(_:content:)", builder = "content")
    )]
    pub fn with_content_text(
        platform: Platform,
        name: &Text,
        content: Content,
    ) -> CommandMenu<Content> {
        let _ = (name, content);
        platform.never()
    }
}

/// `SwiftUI.Commands`, which a type conforms to itself.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "SwiftUI.Commands"))]
pub trait Commands: Sized {
    /// `SwiftUI.Commands.body`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "body", property))]
    fn body(&self, main: MainThread) -> impl Commands;
}

/// `some SwiftUI.Commands`: a value only Swift knows the type of.
#[cfg_attr(rydshift, rydshift_tool::apple(opaque = "SwiftUI.Commands"))]
pub struct SomeCommands {
    absent: Absent,
}

/// The platform's own conformance of `some SwiftUI.Commands` to `SwiftUI.Commands`.
impl Commands for SomeCommands {
    fn body(&self, main: MainThread) -> impl Commands {
        let _ = self.absent;
        main.never::<SomeCommands>()
    }
}

/// `SwiftUI.CommandsBuilder`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.CommandsBuilder"))]
pub struct CommandsBuilder {
    pub(crate) absent: Absent,
}

impl Clone for CommandsBuilder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CommandsBuilder {
    /// `SwiftUI.CommandsBuilder.buildBlock()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "buildBlock()"))]
    pub fn build_block(platform: Platform) -> EmptyCommands {
        platform.never()
    }
}

/// `SwiftUI.CompactDatePickerStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.CompactDatePickerStyle")
)]
pub struct CompactDatePickerStyle {
    pub(crate) absent: Absent,
}

impl Clone for CompactDatePickerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CompactDatePickerStyle {
    /// `SwiftUI.CompactDatePickerStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> CompactDatePickerStyle {
        platform.never()
    }

    /// `SwiftUI.CompactDatePickerStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &DatePickerStyleConfiguration,
    ) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.CompactMenuControlGroupStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.CompactMenuControlGroupStyle")
)]
pub struct CompactMenuControlGroupStyle {
    pub(crate) absent: Absent,
}

impl Clone for CompactMenuControlGroupStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
