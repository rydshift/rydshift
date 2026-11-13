//! `std::env`: the process's arguments and environment, the directories it knows, and the paths
//! a variable of the environment lists. Its iterators are `IteratorType`s.

/// A type of `std::env` other than an iterator.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum EnvType {
    /// `env::VarError`: no such variable, or one whose value is not UTF-8, which it holds.
    VarError,
    /// `env::JoinPathsError`: a path that holds the separator, which no list of paths can hold.
    JoinPathsError,
}

impl EnvType {
    /// The type a definition path names.
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "std::env::VarError" => Self::VarError,
            "std::env::JoinPathsError" => Self::JoinPathsError,
            _ => return None,
        })
    }
}

parsed_items! {
    /// A function of `std::env`.
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum EnvFunction {
        Args = "std::env::args",
        ArgsOs = "std::env::args_os",
        Vars = "std::env::vars",
        VarsOs = "std::env::vars_os",
        Var = "std::env::var",
        VarOs = "std::env::var_os",
        SetVar = "std::env::set_var",
        RemoveVar = "std::env::remove_var",
        CurrentDir = "std::env::current_dir",
        SetCurrentDir = "std::env::set_current_dir",
        CurrentExe = "std::env::current_exe",
        HomeDir = "std::env::home_dir",
        TempDir = "std::env::temp_dir",
        SplitPaths = "std::env::split_paths",
        JoinPaths = "std::env::join_paths",
    }
}

impl EnvFunction {
    /// The name of the runtime's function that makes the call, the same in each back end's
    /// runtime.
    pub const fn runtime_name(self) -> &'static str {
        match self {
            Self::Args => "args",
            Self::ArgsOs => "argsOs",
            Self::Vars => "vars",
            Self::VarsOs => "varsOs",
            Self::Var => "variable",
            Self::VarOs => "variableOs",
            Self::SetVar => "setVariable",
            Self::RemoveVar => "removeVariable",
            Self::CurrentDir => "currentDir",
            Self::SetCurrentDir => "setCurrentDir",
            Self::CurrentExe => "currentExe",
            Self::HomeDir => "homeDir",
            Self::TempDir => "tempDir",
            Self::SplitPaths => "splitPaths",
            Self::JoinPaths => "joinPaths",
        }
    }

    /// Whether it takes a value it drops once it returns: a variable's name or value, a path,
    /// or the iterator of the paths it joins.
    pub const fn takes_values(self) -> bool {
        matches!(
            self,
            Self::Var
                | Self::VarOs
                | Self::SetVar
                | Self::RemoveVar
                | Self::SetCurrentDir
                | Self::JoinPaths
        )
    }

    /// Whether its operand is viewed as operating-system text by an `AsRef<OsStr>` it is bound
    /// by: a variable's name or value, a list of paths, and a path, by `AsRef<Path>`.
    pub const fn views_operands(self) -> bool {
        matches!(
            self,
            Self::Var
                | Self::VarOs
                | Self::SetVar
                | Self::RemoveVar
                | Self::SetCurrentDir
                | Self::SplitPaths
        )
    }
}
