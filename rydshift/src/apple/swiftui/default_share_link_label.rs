// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.DefaultShareLinkLabel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DefaultShareLinkLabel")
)]
pub struct DefaultShareLinkLabel {
    pub(crate) absent: Absent,
}

impl Clone for DefaultShareLinkLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.DefaultTabLabel`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.DefaultTabLabel"))]
pub struct DefaultTabLabel {
    pub(crate) absent: Absent,
}

impl Clone for DefaultTabLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.DefaultTabViewStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DefaultTabViewStyle")
)]
pub struct DefaultTabViewStyle {
    pub(crate) absent: Absent,
}

impl Clone for DefaultTabViewStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DefaultTabViewStyle {
    /// `SwiftUI.DefaultTabViewStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> DefaultTabViewStyle {
        platform.never()
    }
}

/// `SwiftUI.DefaultTextFieldStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DefaultTextFieldStyle")
)]
pub struct DefaultTextFieldStyle {
    pub(crate) absent: Absent,
}

impl Clone for DefaultTextFieldStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DefaultTextFieldStyle {
    /// `SwiftUI.DefaultTextFieldStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> DefaultTextFieldStyle {
        platform.never()
    }
}

/// `SwiftUI.DefaultToggleStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DefaultToggleStyle")
)]
pub struct DefaultToggleStyle {
    pub(crate) absent: Absent,
}

impl Clone for DefaultToggleStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DefaultToggleStyle {
    /// `SwiftUI.DefaultToggleStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> DefaultToggleStyle {
        platform.never()
    }
}

/// `SwiftUI.DefaultWindowStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.DefaultWindowStyle", available = "macOS 15.0")
)]
pub struct DefaultWindowStyle {
    pub(crate) absent: Absent,
}

impl Clone for DefaultWindowStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DefaultWindowStyle {
    /// `SwiftUI.DefaultWindowStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> DefaultWindowStyle {
        platform.never()
    }
}

/// `SwiftUI.DefaultWindowToolbarStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.DefaultWindowToolbarStyle",
        available = "macOS 15.0"
    )
)]
pub struct DefaultWindowToolbarStyle {
    pub(crate) absent: Absent,
}

impl Clone for DefaultWindowToolbarStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DefaultWindowToolbarStyle {
    /// `SwiftUI.DefaultWindowToolbarStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> DefaultWindowToolbarStyle {
        platform.never()
    }
}

/// `SwiftUI.DefaultWindowVisibilityToggleLabel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.DefaultWindowVisibilityToggleLabel",
        available = "macOS 15.0"
    )
)]
pub struct DefaultWindowVisibilityToggleLabel {
    pub(crate) absent: Absent,
}

impl Clone for DefaultWindowVisibilityToggleLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.DialogSeverity`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.DialogSeverity"))]
pub struct DialogSeverity {
    pub(crate) absent: Absent,
}

impl Clone for DialogSeverity {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl DialogSeverity {
    /// `SwiftUI.DialogSeverity.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> DialogSeverity {
        platform.never()
    }

    /// `SwiftUI.DialogSeverity.critical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "critical"))]
    pub fn critical(platform: Platform) -> DialogSeverity {
        platform.never()
    }

    /// `SwiftUI.DialogSeverity.standard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standard"))]
    pub fn standard(platform: Platform) -> DialogSeverity {
        platform.never()
    }
}

/// `SwiftUICore.DisabledTextSelectability`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.DisabledTextSelectability")
)]
pub struct DisabledTextSelectability {
    pub(crate) absent: Absent,
}

impl Clone for DisabledTextSelectability {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
