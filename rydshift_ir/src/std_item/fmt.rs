//! Formatting and printing.

/// The formatting traits a placeholder selects.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum FmtTrait {
    Display,
    Debug,
    Octal,
    LowerHex,
    UpperHex,
    Binary,
    LowerExp,
    UpperExp,
    Pointer,
}

impl FmtTrait {
    /// The placeholder that formats through the trait.
    pub const fn placeholder(self) -> &'static str {
        match self {
            Self::Display => "{}",
            Self::Debug => "{:?}",
            Self::Octal => "{:o}",
            Self::LowerHex => "{:x}",
            Self::UpperHex => "{:X}",
            Self::Binary => "{:b}",
            Self::LowerExp => "{:e}",
            Self::UpperExp => "{:E}",
            Self::Pointer => "{:p}",
        }
    }
}

named_methods! {
    /// A method of `Formatter` that a back end's formatter has under the same name, taking
    /// the same operands.
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum FormatterMethod {
        WriteStr = "write_str",
        Pad = "pad",
        PadIntegral = "pad_integral",
        Alternate = "alternate",
        Width = "width",
        Precision = "precision",
        Fill = "fill",
        Align = "align",
        SignPlus = "sign_plus",
        SignMinus = "sign_minus",
        SignAwareZeroPad = "sign_aware_zero_pad",
        DebugStructFieldsFinish = "debug_struct_fields_finish",
        DebugTupleFieldsFinish = "debug_tuple_fields_finish",
        DebugStruct = "debug_struct",
        DebugTuple = "debug_tuple",
        DebugList = "debug_list",
        DebugSet = "debug_set",
        DebugMap = "debug_map",
        DebugCLikeEnumWriteStr = "debug_c_like_enum_write_str",
    }
}

/// A builder a `Formatter` gives for writing a value's `Debug` by its parts.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum DebugBuilder {
    Struct,
    Tuple,
    List,
    Set,
    Map,
}

impl DebugBuilder {
    fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "DebugStruct" => Self::Struct,
            "DebugTuple" => Self::Tuple,
            "DebugList" => Self::List,
            "DebugSet" => Self::Set,
            "DebugMap" => Self::Map,
            _ => return None,
        })
    }
}

named_methods! {
    /// A method of a `Debug` builder, which the back end's builders have under the same name.
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum BuilderMethod {
        Field = "field",
        Entry = "entry",
        Entries = "entries",
        Key = "key",
        Value = "value",
        Finish = "finish",
        FinishNonExhaustive = "finish_non_exhaustive",
    }
}

/// What `fmt::Write` appends to its writer.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum Written {
    /// `write_fmt`: formatted arguments.
    Arguments,
    /// `write_str`: text.
    Text,
    /// `write_char`: one character.
    Char,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum FmtFunction {
    /// `Arguments::from_str`: a template with no placeholders.
    ArgumentsFromStr,
    /// `Arguments::as_str`: the text of a template with no placeholders.
    ArgumentsAsStr,
    /// `Argument::new_display` and its siblings: one argument with the trait that formats it.
    ArgumentNew(FmtTrait),
    ArgumentCount,
    /// `alloc::fmt::format`: renders arguments to a `String`.
    Format,
    /// `std::io::_print`, behind `print!` and `println!`.
    Print,
    /// `std::io::_eprint`, behind `eprint!` and `eprintln!`.
    Eprint,
    /// `core::hint::must_use`: returns its argument.
    MustUse,
    /// A method of `fmt::Write`, on a `String` or a `Formatter`.
    Write(Written),
    Formatter(FormatterMethod),
    DebugStructFinish(u8),
    DebugTupleFinish(u8),
    /// A method of a `Debug` builder.
    Builder(DebugBuilder, BuilderMethod),
}

impl FmtFunction {
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "core::fmt::Arguments::from_str" | "core::fmt::Arguments::from_str_nonconst" => {
                Self::ArgumentsFromStr
            }
            "core::fmt::Arguments::as_str" => Self::ArgumentsAsStr,
            "core::fmt::rt::Argument::new_display" => Self::ArgumentNew(FmtTrait::Display),
            "core::fmt::rt::Argument::new_debug" => Self::ArgumentNew(FmtTrait::Debug),
            "core::fmt::rt::Argument::new_octal" => Self::ArgumentNew(FmtTrait::Octal),
            "core::fmt::rt::Argument::new_lower_hex" => Self::ArgumentNew(FmtTrait::LowerHex),
            "core::fmt::rt::Argument::new_upper_hex" => Self::ArgumentNew(FmtTrait::UpperHex),
            "core::fmt::rt::Argument::new_binary" => Self::ArgumentNew(FmtTrait::Binary),
            "core::fmt::rt::Argument::new_lower_exp" => Self::ArgumentNew(FmtTrait::LowerExp),
            "core::fmt::rt::Argument::new_upper_exp" => Self::ArgumentNew(FmtTrait::UpperExp),
            "core::fmt::rt::Argument::new_pointer" => Self::ArgumentNew(FmtTrait::Pointer),
            "core::fmt::rt::Argument::from_usize" => Self::ArgumentCount,
            "alloc::fmt::format" => Self::Format,
            "std::io::stdio::_print" => Self::Print,
            "std::io::stdio::_eprint" => Self::Eprint,
            "core::hint::must_use" => Self::MustUse,
            "core::fmt::Formatter::write_fmt" | "core::fmt::Write::write_fmt" => {
                Self::Write(Written::Arguments)
            }
            "core::fmt::Write::write_str" => Self::Write(Written::Text),
            "core::fmt::Write::write_char" => Self::Write(Written::Char),
            "core::fmt::Formatter::debug_struct_field1_finish" => Self::DebugStructFinish(1),
            "core::fmt::Formatter::debug_struct_field2_finish" => Self::DebugStructFinish(2),
            "core::fmt::Formatter::debug_struct_field3_finish" => Self::DebugStructFinish(3),
            "core::fmt::Formatter::debug_struct_field4_finish" => Self::DebugStructFinish(4),
            "core::fmt::Formatter::debug_struct_field5_finish" => Self::DebugStructFinish(5),
            "core::fmt::Formatter::debug_tuple_field1_finish" => Self::DebugTupleFinish(1),
            "core::fmt::Formatter::debug_tuple_field2_finish" => Self::DebugTupleFinish(2),
            "core::fmt::Formatter::debug_tuple_field3_finish" => Self::DebugTupleFinish(3),
            "core::fmt::Formatter::debug_tuple_field4_finish" => Self::DebugTupleFinish(4),
            "core::fmt::Formatter::debug_tuple_field5_finish" => Self::DebugTupleFinish(5),
            _ => {
                if let Some(method) = path.strip_prefix("core::fmt::builders::") {
                    let (builder, method) = method.split_once("::")?;
                    return Some(Self::Builder(
                        DebugBuilder::parse(builder)?,
                        BuilderMethod::parse(method)?,
                    ));
                }
                return FormatterMethod::parse(path.strip_prefix("core::fmt::Formatter::")?)
                    .map(Self::Formatter);
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{BuilderMethod, DebugBuilder, FmtFunction, FmtTrait, FormatterMethod};

    #[test]
    fn parses_argument_constructors_with_their_trait() {
        assert_eq!(
            FmtFunction::parse("core::fmt::rt::Argument::new_debug"),
            Some(FmtFunction::ArgumentNew(FmtTrait::Debug))
        );
        assert_eq!(
            FmtFunction::parse("std::io::stdio::_print"),
            Some(FmtFunction::Print)
        );
    }

    #[test]
    fn parses_a_formatter_method_by_its_name() {
        assert_eq!(
            FmtFunction::parse("core::fmt::Formatter::sign_aware_zero_pad"),
            Some(FmtFunction::Formatter(FormatterMethod::SignAwareZeroPad))
        );
        assert_eq!(
            FmtFunction::parse("core::fmt::Formatter::debug_list"),
            Some(FmtFunction::Formatter(FormatterMethod::DebugList))
        );
        assert_eq!(
            FmtFunction::parse("core::fmt::builders::DebugMap::entries"),
            Some(FmtFunction::Builder(
                DebugBuilder::Map,
                BuilderMethod::Entries
            ))
        );
        assert_eq!(
            FmtFunction::parse("core::fmt::builders::DebugMap::unknown"),
            None
        );
    }

    #[test]
    fn rejects_other_paths() {
        assert_eq!(FmtFunction::parse("core::fmt::rt::Argument::new"), None);
    }

    #[test]
    fn parses_a_pointer_argument() {
        assert_eq!(
            FmtFunction::parse("core::fmt::rt::Argument::new_pointer"),
            Some(FmtFunction::ArgumentNew(FmtTrait::Pointer))
        );
    }
}
