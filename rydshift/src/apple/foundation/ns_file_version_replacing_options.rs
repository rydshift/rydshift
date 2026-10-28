// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSFileVersion.ReplacingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSFileVersion.ReplacingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsFileVersionReplacingOptions(pub usize);

impl NsFileVersionReplacingOptions {
    /// `Foundation.NSFileVersion.ReplacingOptions.byMoving`.
    pub const BY_MOVING: NsFileVersionReplacingOptions = NsFileVersionReplacingOptions(1);
}

impl std::ops::BitOr for NsFileVersionReplacingOptions {
    type Output = NsFileVersionReplacingOptions;

    fn bitor(self, other: NsFileVersionReplacingOptions) -> NsFileVersionReplacingOptions {
        NsFileVersionReplacingOptions(self.0 | other.0)
    }
}

/// `Foundation.NSGetCommand`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSGetCommand",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsGetCommand {
    pub(crate) absent: Absent,
}

impl Clone for NsGetCommand {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsGetCommand {
    /// The value as a `Foundation.NSScriptCommand`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_script_command(&self) -> NsScriptCommand {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSGetCommand`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsGetCommand> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsGetCommand) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsGetCommand {
    /// `Foundation.NSGetCommand.init(commandDescription:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(commandDescription:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_command_description(
        platform: Platform,
        command_def: &NsScriptCommandDescription,
    ) -> NsGetCommand {
        let _ = command_def;
        platform.never()
    }

    /// `Foundation.NSGetCommand.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsGetCommand> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.NSGetCommand.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsGetCommand {
        platform.never()
    }
}

/// `Foundation.NSGrammaticalCase`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "Foundation.NSGrammaticalCase"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsGrammaticalCase(pub isize);

impl NsGrammaticalCase {
    /// `Foundation.NSGrammaticalCase.notSet`.
    pub const NOT_SET: NsGrammaticalCase = NsGrammaticalCase(0);

    /// `Foundation.NSGrammaticalCase.nominative`.
    pub const NOMINATIVE: NsGrammaticalCase = NsGrammaticalCase(1);

    /// `Foundation.NSGrammaticalCase.accusative`.
    pub const ACCUSATIVE: NsGrammaticalCase = NsGrammaticalCase(2);

    /// `Foundation.NSGrammaticalCase.dative`.
    pub const DATIVE: NsGrammaticalCase = NsGrammaticalCase(3);

    /// `Foundation.NSGrammaticalCase.genitive`.
    pub const GENITIVE: NsGrammaticalCase = NsGrammaticalCase(4);

    /// `Foundation.NSGrammaticalCase.prepositional`.
    pub const PREPOSITIONAL: NsGrammaticalCase = NsGrammaticalCase(5);

    /// `Foundation.NSGrammaticalCase.ablative`.
    pub const ABLATIVE: NsGrammaticalCase = NsGrammaticalCase(6);

    /// `Foundation.NSGrammaticalCase.adessive`.
    pub const ADESSIVE: NsGrammaticalCase = NsGrammaticalCase(7);

    /// `Foundation.NSGrammaticalCase.allative`.
    pub const ALLATIVE: NsGrammaticalCase = NsGrammaticalCase(8);

    /// `Foundation.NSGrammaticalCase.elative`.
    pub const ELATIVE: NsGrammaticalCase = NsGrammaticalCase(9);

    /// `Foundation.NSGrammaticalCase.illative`.
    pub const ILLATIVE: NsGrammaticalCase = NsGrammaticalCase(10);

    /// `Foundation.NSGrammaticalCase.essive`.
    pub const ESSIVE: NsGrammaticalCase = NsGrammaticalCase(11);

    /// `Foundation.NSGrammaticalCase.inessive`.
    pub const INESSIVE: NsGrammaticalCase = NsGrammaticalCase(12);

    /// `Foundation.NSGrammaticalCase.locative`.
    pub const LOCATIVE: NsGrammaticalCase = NsGrammaticalCase(13);

    /// `Foundation.NSGrammaticalCase.translative`.
    pub const TRANSLATIVE: NsGrammaticalCase = NsGrammaticalCase(14);
}

/// `Foundation.NSGrammaticalDefiniteness`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSGrammaticalDefiniteness")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsGrammaticalDefiniteness(pub isize);

impl NsGrammaticalDefiniteness {
    /// `Foundation.NSGrammaticalDefiniteness.notSet`.
    pub const NOT_SET: NsGrammaticalDefiniteness = NsGrammaticalDefiniteness(0);

    /// `Foundation.NSGrammaticalDefiniteness.indefinite`.
    pub const INDEFINITE: NsGrammaticalDefiniteness = NsGrammaticalDefiniteness(1);

    /// `Foundation.NSGrammaticalDefiniteness.definite`.
    pub const DEFINITE: NsGrammaticalDefiniteness = NsGrammaticalDefiniteness(2);
}

/// `Foundation.NSGrammaticalDetermination`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSGrammaticalDetermination")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsGrammaticalDetermination(pub isize);

impl NsGrammaticalDetermination {
    /// `Foundation.NSGrammaticalDetermination.notSet`.
    pub const NOT_SET: NsGrammaticalDetermination = NsGrammaticalDetermination(0);

    /// `Foundation.NSGrammaticalDetermination.independent`.
    pub const INDEPENDENT: NsGrammaticalDetermination = NsGrammaticalDetermination(1);

    /// `Foundation.NSGrammaticalDetermination.dependent`.
    pub const DEPENDENT: NsGrammaticalDetermination = NsGrammaticalDetermination(2);
}

/// `Foundation.NSGrammaticalGender`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "Foundation.NSGrammaticalGender"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsGrammaticalGender(pub isize);

impl NsGrammaticalGender {
    /// `Foundation.NSGrammaticalGender.notSet`.
    pub const NOT_SET: NsGrammaticalGender = NsGrammaticalGender(0);

    /// `Foundation.NSGrammaticalGender.feminine`.
    pub const FEMININE: NsGrammaticalGender = NsGrammaticalGender(1);

    /// `Foundation.NSGrammaticalGender.masculine`.
    pub const MASCULINE: NsGrammaticalGender = NsGrammaticalGender(2);

    /// `Foundation.NSGrammaticalGender.neuter`.
    pub const NEUTER: NsGrammaticalGender = NsGrammaticalGender(3);
}
