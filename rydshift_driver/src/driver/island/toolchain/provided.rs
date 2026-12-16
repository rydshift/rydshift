//! `rydshift island-toolchain`: what a back end's islands are compiled with, for each of its
//! targets, made where it is not yet and said as JSON, so a crate written by hand can be compiled
//! as an island is.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use rydshift_ir::backend::IslandSupport;
use rydshift_ir::plugin::{Islands, Options};
use rydshift_ir::translation::{Panics, Strategy};
use serde::Serialize;

use super::super::super::back_end::{Plugin, named_capabilities};
use super::super::super::toolchain::Toolchain;
use super::host_numbering::host_numbering;
use super::{island_toolchain, kept};
use super::spec::known;
use super::tables;

/// What an island of one target is compiled with, by path.
#[derive(Serialize)]
struct Provided {
    triple: String,
    specification: PathBuf,
    /// Where the C library is, unless it is the machine's own.
    native: Option<PathBuf>,
    /// The sysroot of each way a program panics, by the name a build's configuration gives it.
    sysroots: BTreeMap<&'static str, PathBuf>,
}

/// Makes what the islands of the back end `name` are compiled with, and writes where it is to
/// `out`.
pub(in crate::driver) fn provide(name: &str, out: &Path) -> Result<ExitCode, String> {
    let plugin = Plugin::named(
        name,
        Options {
            islands: Islands::Enabled,
        },
    )?;
    let capabilities = named_capabilities(&plugin, name)?;
    let IslandSupport::Enabled(host) = &capabilities.islands else {
        return Err(format!("rydshift: the back end `{name}` has no islands"));
    };
    let toolchain = Toolchain::linked()?;
    // A crate written by hand is analysed for the host, whose widest atomic the island answers by,
    // and whose numbering its C library takes.
    let atomic_width = known(rustc_session::config::host_tuple())?.max_atomic_width();
    let table_group = tables::host_group();
    let numbering = host_numbering(&toolchain, &kept(&toolchain)?)?;
    let mut provided = Vec::new();
    for target in [&host.target, &host.threaded] {
        let island =
            island_toolchain(&toolchain, target, (atomic_width, table_group, &numbering))?;
        provided.push(Provided {
            triple: island.name().to_owned(),
            specification: island.specification(),
            native: island.native().map(Path::to_path_buf),
            sysroots: Panics::ALL
                .iter()
                .map(|panics| (panics.as_text(), island.sysroot(*panics)))
                .collect(),
        });
    }
    let text = serde_json::to_string_pretty(&provided)
        .map_err(|error| format!("cannot write what islands are compiled with: {error}"))?;
    std::fs::write(out, text)
        .map_err(|error| format!("cannot write {}: {error}", out.display()))?;
    Ok(ExitCode::SUCCESS)
}
