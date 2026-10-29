// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl CompactMenuControlGroupStyle {
    /// `SwiftUI.CompactMenuControlGroupStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> CompactMenuControlGroupStyle {
        platform.never()
    }
}
