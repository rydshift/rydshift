// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl PresentationIntentTableColumn {
    /// `Foundation.PresentationIntent.TableColumn.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> PresentationIntentTableColumnAlignment {
        match self.absent {}
    }

    /// Sets `Foundation.PresentationIntent.TableColumn.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment", set))]
    pub fn set_alignment(&mut self, value: PresentationIntentTableColumnAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.PresentationIntent.TableColumn.init(alignment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(alignment:)"))]
    pub fn with_alignment(
        platform: Platform,
        alignment: PresentationIntentTableColumnAlignment,
    ) -> PresentationIntentTableColumn {
        let _ = alignment;
        platform.never()
    }

    /// `Foundation.PresentationIntent.TableColumn.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.PresentationIntent.TableColumn.Alignment`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.PresentationIntent.TableColumn.Alignment")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PresentationIntentTableColumnAlignment {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "left"))]
    Left,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "center"))]
    Center,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "right"))]
    Right,
}

/// `Foundation.Process`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.Process",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct Process {
    absent: Absent,
}

impl Clone for Process {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Process {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.Process`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<Process> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &Process) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Process {
    /// `Foundation.Process.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> Process {
        platform.never()
    }

    /// `Foundation.Process.executableURL`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "executableURL", available = "macOS 15.0")
    )]
    pub fn executable_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `Foundation.Process.executableURL`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "executableURL", set, available = "macOS 15.0")
    )]
    pub fn set_executable_url(&self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Process.arguments`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "arguments", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn arguments(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `Foundation.Process.arguments`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "arguments",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_arguments(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Process.currentDirectoryURL`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "currentDirectoryURL", available = "macOS 15.0")
    )]
    pub fn current_directory_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `Foundation.Process.currentDirectoryURL`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "currentDirectoryURL", set, available = "macOS 15.0")
    )]
    pub fn set_current_directory_url(&self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Process.launchRequirementData`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "launchRequirementData", available = "macOS 15.0")
    )]
    pub fn launch_requirement_data(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// Sets `Foundation.Process.launchRequirementData`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "launchRequirementData", set, available = "macOS 15.0")
    )]
    pub fn set_launch_requirement_data(&self, value: Option<&[u8]>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Process.run()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "run()", throws, available = "macOS 15.0")
    )]
    pub fn run(&self) -> Result<(), Error> {
        match self.absent {}
    }
}
