//! The C an island's C library translates its numbers with, generated from the island's values:
//! WASI's value of each name, as `__RYDSHIFT_WASI_<name>`, and a function for each argument that
//! crosses to WASI or the host as WASI numbers it, and for each answer that crosses back.

use rydshift_ir::island::numbering::{Family, LibcName};

use super::values::{IslandValues, c_literal, island_value};

/// Writes `line` and the end of it.
fn line(text: &mut String, line: &str) {
    text.push_str(line);
    text.push('\n');
}

/// Where the header is included from, under the bottom half's private headers.
pub(super) const HEADER: &str = "wasi/rydshift_numbering.h";

/// The source, beside the C library's own, which the patch lists.
pub(super) const SOURCE: &str = "rydshift_numbering.c";

/// The names of the access mode, which a file is opened with one of.
const ACCESS: [LibcName; 3] = [LibcName::ORdonly, LibcName::OWronly, LibcName::ORdwr];

/// The header: WASI's values and the translations' declarations.
pub(super) fn header() -> String {
    let mut text = String::from(
        "// WASI's values of the names an island numbers as its program's target does, and what\n// translates between the two.\n\n#ifndef __rydshift_numbering_h\n#define __rydshift_numbering_h\n\n",
    );
    for name in LibcName::ALL {
        line(
            &mut text,
            &format!(
                "#define __RYDSHIFT_WASI_{} {}",
                name.name(),
                c_literal(name.family(), name.wasi())
            ),
        );
    }
    text.push('\n');
    for declaration in [
        "int __rydshift_errno_from_wasi(int value);",
        "int __rydshift_open_flags_to_wasi(int value);",
        "int __rydshift_open_flags_from_wasi(int value);",
        "int __rydshift_status_flags_to_wasi(int value);",
        "int __rydshift_family_to_wasi(int value);",
        "int __rydshift_family_from_wasi(int value);",
        "int __rydshift_socket_type_to_wasi(int value);",
        "int __rydshift_socket_type_from_wasi(int value);",
        "int __rydshift_level_to_wasi(int value);",
        "int __rydshift_level_from_wasi(int value);",
        "int __rydshift_option_to_wasi(int level, int name);",
        "int __rydshift_message_flags_to_wasi(int value);",
        "int __rydshift_shutdown_to_wasi(int value);",
        "int __rydshift_address_error_to_wasi(int value);",
        "int __rydshift_address_error_from_wasi(int value);",
    ] {
        text.push_str(declaration);
        text.push('\n');
    }
    text.push_str("\n#endif\n");
    text
}

/// The names of `family`, each with the island's value and WASI's.
fn of_family(island: &IslandValues, family: Family) -> Vec<(i64, i64)> {
    LibcName::ALL
        .iter()
        .filter(|name| name.family() == family)
        .map(|name| (island_value(island, *name), name.wasi()))
        .collect()
}

/// The cases of a switch from each of `pairs`' first values to its second, a value given once.
fn cases(text: &mut String, family: Family, pairs: &[(i64, i64)]) {
    let mut seen = Vec::new();
    for (from, to) in pairs {
        if seen.contains(from) {
            continue;
        }
        seen.push(*from);
        line(
            text,
            &format!(
                "  case {}: return {};",
                c_literal(family, *from),
                c_literal(family, *to)
            ),
        );
    }
}

/// A function of one value of `family`, `to_wasi` or back, with what an unknown value becomes.
fn switched(
    text: &mut String,
    function: &str,
    family: Family,
    (pairs, otherwise, zero): (&[(i64, i64)], &str, bool),
) {
    line(
        text,
        &format!("int {function}(int value) {{\n  switch (value) {{"),
    );
    if zero {
        text.push_str("  case 0: return 0;\n");
    }
    cases(text, family, pairs);
    line(text, &format!("  default: return {otherwise};\n  }}\n}}\n"));
}

/// A function of flags of `pairs`, each taken where all its bits are set, the widest first; bits
/// of no flag are kept where `kept` says.
fn flags(text: &mut String, function: &str, pairs: &[(i64, i64)], kept: bool) {
    let mut pairs: Vec<(i64, i64)> = pairs
        .iter()
        .copied()
        .filter(|(from, _)| *from != 0)
        .collect();
    pairs.sort_by_key(|(from, _)| std::cmp::Reverse(from.count_ones()));
    line(
        text,
        &format!("int {function}(int value) {{\n  int translated = 0;\n  int rest = value;"),
    );
    for (from, to) in pairs {
        line(
            text,
            &format!(
                "  if ((rest & {from:#x}) == {from:#x}) {{\n    translated |= {to:#x};\n    rest &= ~{from:#x};\n  }}"
            ),
        );
    }
    if kept {
        text.push_str("  translated |= rest;\n");
    }
    text.push_str("  return translated;\n}\n\n");
}

/// The source of the translations of `island`.
pub(super) fn source(island: &IslandValues) -> String {
    let mut text = format!(
        "// What an island's C library translates its numbers with, between its program's target's and\n// WASI's.\n\n#include <limits.h>\n#include <{HEADER}>\n\n"
    );
    let to_wasi = |family| of_family(island, family);
    let from_wasi = |family| -> Vec<(i64, i64)> {
        of_family(island, family)
            .into_iter()
            .map(|(island, wasi)| (wasi, island))
            .collect()
    };
    switched(
        &mut text,
        "__rydshift_errno_from_wasi",
        Family::Errno,
        (&from_wasi(Family::Errno), "value", true),
    );
    open_flags(&mut text, island);
    for (function, family, otherwise) in [
        (
            "__rydshift_family_to_wasi",
            Family::AddressFamily,
            "INT_MIN",
        ),
        ("__rydshift_level_to_wasi", Family::Level, "INT_MIN"),
        ("__rydshift_shutdown_to_wasi", Family::Shutdown, "INT_MIN"),
    ] {
        switched(
            &mut text,
            function,
            family,
            (&to_wasi(family), otherwise, false),
        );
    }
    for (function, family) in [
        ("__rydshift_family_from_wasi", Family::AddressFamily),
        ("__rydshift_level_from_wasi", Family::Level),
    ] {
        switched(
            &mut text,
            function,
            family,
            (&from_wasi(family), "value", false),
        );
    }
    switched(
        &mut text,
        "__rydshift_address_error_to_wasi",
        Family::AddressInfoError,
        (&to_wasi(Family::AddressInfoError), "value", true),
    );
    switched(
        &mut text,
        "__rydshift_address_error_from_wasi",
        Family::AddressInfoError,
        (&from_wasi(Family::AddressInfoError), "value", true),
    );
    socket_types(&mut text, island);
    options(&mut text, island);
    flags(
        &mut text,
        "__rydshift_message_flags_to_wasi",
        &to_wasi(Family::MessageFlag),
        true,
    );
    text
}

/// A socket's type and its flags, which one value holds together.
fn socket_types(text: &mut String, island: &IslandValues) {
    let nonblock = island_value(island, LibcName::SockNonblock);
    let cloexec = island_value(island, LibcName::SockCloexec);
    let mask = nonblock | cloexec;
    let wasi_mask = LibcName::SockNonblock.wasi() | LibcName::SockCloexec.wasi();
    let kinds = of_family(island, Family::SocketType);
    let socket_flags = of_family(island, Family::SocketFlag);
    let back = |pairs: &[(i64, i64)]| -> Vec<(i64, i64)> {
        pairs
            .iter()
            .map(|(island, wasi)| (*wasi, *island))
            .collect()
    };
    switched(
        text,
        "__rydshift_socket_kind_to_wasi",
        Family::SocketType,
        (&kinds, "INT_MIN", true),
    );
    switched(
        text,
        "__rydshift_socket_kind_from_wasi",
        Family::SocketType,
        (&back(&kinds), "value", true),
    );
    flags(
        text,
        "__rydshift_socket_flags_to_wasi",
        &socket_flags,
        false,
    );
    flags(
        text,
        "__rydshift_socket_flags_from_wasi",
        &back(&socket_flags),
        false,
    );
    line(
        text,
        &format!(
            "int __rydshift_socket_type_to_wasi(int value) {{\n  return __rydshift_socket_kind_to_wasi(value & ~{mask:#x}) | __rydshift_socket_flags_to_wasi(value & {mask:#x});\n}}\n"
        ),
    );
    line(
        text,
        &format!(
            "int __rydshift_socket_type_from_wasi(int value) {{\n  return __rydshift_socket_kind_from_wasi(value & ~{wasi_mask:#x}) | __rydshift_socket_flags_from_wasi(value & {wasi_mask:#x});\n}}\n"
        ),
    );
}

/// The name of an option, which is told by its level's family.
fn options(text: &mut String, island: &IslandValues) {
    text.push_str("int __rydshift_option_to_wasi(int level, int name) {\n  switch (level) {\n");
    let mut seen = Vec::new();
    for (level, family) in [
        (LibcName::SolSocket, Family::SocketOption),
        (LibcName::IpprotoIp, Family::IpOption),
        (LibcName::IpprotoIpv6, Family::Ipv6Option),
        (LibcName::IpprotoTcp, Family::TcpOption),
    ] {
        let value = island_value(island, level);
        if seen.contains(&value) {
            continue;
        }
        seen.push(value);
        line(
            text,
            &format!(
                "  case {}:\n    switch (name) {{",
                c_literal(Family::Level, value)
            ),
        );
        cases(text, family, &of_family(island, family));
        text.push_str("    default: return INT_MIN;\n    }\n");
    }
    text.push_str("  default: return name;\n  }\n}\n\n");
}

/// A file's flags: its access mode, one of a few values, and the flags of its status, bits.
fn open_flags(text: &mut String, island: &IslandValues) {
    let accmode = island_value(island, LibcName::OAccmode);
    let wasi_accmode = LibcName::OAccmode.wasi();
    let exclusive = [LibcName::OExec, LibcName::OSearch];
    // O_EXEC and O_SEARCH are modes of access where the target counts them among its modes,
    // and flags of the status otherwise.
    let is_mode = |name: LibcName| {
        let value = island_value(island, name);
        ACCESS.contains(&name) || (exclusive.contains(&name) && value != 0 && value & !accmode == 0)
    };
    let status: Vec<(i64, i64)> = LibcName::ALL
        .iter()
        .filter(|name| {
            name.family() == Family::OpenFlag && **name != LibcName::OAccmode && !is_mode(**name)
        })
        .map(|name| (island_value(island, *name), name.wasi()))
        .collect();
    let modes: Vec<(i64, i64)> = LibcName::ALL
        .iter()
        .filter(|name| name.family() == Family::OpenFlag && is_mode(**name))
        .map(|name| (island_value(island, *name), name.wasi()))
        .collect();
    flags(text, "__rydshift_status_flags_to_wasi", &status, false);
    let back: Vec<(i64, i64)> = status
        .iter()
        .map(|(island, wasi)| (*wasi, *island))
        .collect();
    flags(text, "__rydshift_status_flags_from_wasi", &back, false);
    let wasi_exclusive = LibcName::OExec.wasi() | LibcName::OSearch.wasi();
    let rdonly = LibcName::ORdonly.wasi();
    line(
        text,
        &format!(
            "int __rydshift_open_flags_to_wasi(int value) {{\n  int translated = __rydshift_status_flags_to_wasi(value & ~{accmode:#x});\n  // A mode that excludes reading and writing is the mode, read-only as it is numbered.\n  int exclusive = translated & {wasi_exclusive:#x};\n  switch (value & {accmode:#x}) {{"
        ),
    );
    let mut seen = Vec::new();
    for (island_mode, wasi_mode) in &modes {
        if seen.contains(island_mode) {
            continue;
        }
        seen.push(*island_mode);
        if *wasi_mode == rdonly {
            line(
                text,
                &format!(
                    "  case {island_mode:#x}: return translated | (exclusive ? 0 : {wasi_mode:#x});"
                ),
            );
        } else {
            line(
                text,
                &format!("  case {island_mode:#x}: return translated | {wasi_mode:#x};"),
            );
        }
    }
    line(
        text,
        &format!("  default: return translated | {wasi_accmode:#x};\n  }}\n}}\n"),
    );
    line(
        text,
        &format!(
            "int __rydshift_open_flags_from_wasi(int value) {{\n  int translated = __rydshift_status_flags_from_wasi(value & ~{wasi_accmode:#x});\n  switch (value & {wasi_accmode:#x}) {{"
        ),
    );
    let mut seen = Vec::new();
    for name in ACCESS.iter().chain(&exclusive) {
        let wasi = name.wasi();
        if seen.contains(&wasi) {
            continue;
        }
        seen.push(wasi);
        line(
            text,
            &format!(
                "  case {wasi:#x}: return translated | {:#x};",
                island_value(island, *name)
            ),
        );
    }
    text.push_str("  default: return translated;\n  }\n}\n\n");
}

#[cfg(test)]
mod tests {
    use rydshift_ir::island::numbering::{LibcName, Numbering};

    use super::{header, source};

    #[test]
    fn the_header_names_wasi_s_values() {
        let text = header();
        assert!(text.contains("#define __RYDSHIFT_WASI_ENOENT 44\n"));
        assert!(text.contains("#define __RYDSHIFT_WASI_O_WRONLY 0x10000000\n"));
        assert!(text.contains("#define __RYDSHIFT_WASI_AT_FDCWD (-2)\n"));
    }

    #[test]
    fn the_translations_take_the_target_s_numbers_to_wasi_s_and_back() {
        let island = Numbering::of([
            (LibcName::Enoent, 2),
            (LibcName::Eagain, 11),
            (LibcName::Ewouldblock, 11),
            (LibcName::ORdonly, 0),
            (LibcName::OWronly, 1),
            (LibcName::ORdwr, 2),
            (LibcName::OAccmode, 3),
            (LibcName::OCreat, 0x40),
            (LibcName::ONonblock, 0x800),
            (LibcName::AfInet, 2),
            (LibcName::AfInet6, 10),
            (LibcName::SockStream, 1),
            (LibcName::SockNonblock, 0x800),
            (LibcName::SockCloexec, 0x80000),
        ])
        .island();
        let text = source(&island);
        assert!(text.contains("  case 44: return 2;\n"));
        // WASI's would-block is its again, given once.
        assert_eq!(text.matches("  case 6: return 11;\n").count(), 1);
        assert!(text.contains("  case 0x0: return translated | (exclusive ? 0 : 0x4000000);\n"));
        assert!(text.contains("  case 0x1: return translated | 0x10000000;\n"));
        assert!(text.contains("  if ((rest & 0x40) == 0x40) {\n    translated |= 0x1000;\n"));
        assert!(text.contains("int __rydshift_family_to_wasi(int value) {\n  switch (value) {\n"));
        assert!(text.contains("  case 10: return 2;\n"));
        assert!(text.contains("  default: return INT_MIN;\n"));
    }
}
