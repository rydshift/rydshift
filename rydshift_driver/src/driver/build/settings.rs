//! The settings a package is built with, from the command line and `rydshift.toml`.

use std::path::Path;

use rydshift_ir::backend::Capabilities;
use rydshift_ir::plugin::{Islands, Options};
use rydshift_ir::translation::Translation;

use super::Generation;
use crate::driver::back_end::{Plugin, named_capabilities};
use crate::driver::config::Config;
use crate::driver::metadata::{Metadata, Package};

pub(super) struct Settings {
    pub back_end: String,
    pub plugin: Plugin,
    pub capabilities: Capabilities,
    pub islands: Islands,
    pub translation: Translation,
    pub config: Config,
}

impl Settings {
    /// The settings of `package`, where `generation` is what the command line says.
    pub(super) fn of(
        package: &Package,
        metadata: &Metadata,
        generation: &Generation<'_>,
    ) -> Result<Settings, String> {
        let directory = package.manifest_path.parent().unwrap_or(Path::new("."));
        let config = Config::load(&[directory, &metadata.workspace_root])?;
        let islands = if config.islands {
            Islands::Enabled
        } else {
            generation.islands
        };
        let back_end = generation
            .back_end
            .or(config.back_end.as_deref())
            .ok_or("rydshift: the build names no back end: set `backend = \"<name>\"` in rydshift.toml, or pass `--backend <name>`")?
            .to_owned();
        let plugin = Plugin::named(&back_end, Options { islands })?;
        let capabilities = named_capabilities(&plugin, &back_end)?;
        let translation = config.translation(capabilities.decisions.clone())?;
        let settings = Settings {
            back_end,
            plugin,
            capabilities,
            islands,
            translation,
            config,
        };
        settings.check_paths(package, metadata, directory)?;
        Ok(settings)
    }

    /// Refuses a path that names no crate the settings are of: a library or a binary of the
    /// package, or of any package of the workspace where the settings are the workspace's.
    fn check_paths(
        &self,
        package: &Package,
        metadata: &Metadata,
        directory: &Path,
    ) -> Result<(), String> {
        let crates: Vec<String> = if self.config.is_beside(directory) {
            package.crates()
        } else {
            metadata.crates().collect()
        };
        let name = &package.name;
        if let Some(path) = self
            .config
            .forced
            .paths()
            .find(|path| !crates.contains(&path.crate_name))
        {
            return Err(format!(
                "rydshift: `[island]` sets `{path}` aside, and the package `{name}` has no crate `{}`",
                path.crate_name
            ));
        }
        if let Some(scoped) = self
            .translation
            .modules
            .iter()
            .find(|scoped| !crates.contains(&scoped.module.crate_name))
        {
            return Err(format!(
                "rydshift: `[translation.modules.\"{}\"]` names a module of `{}`, and the package `{name}` has no such crate",
                scoped.module, scoped.module.crate_name
            ));
        }
        if !self.config.forced.is_empty() && self.islands == Islands::Disabled {
            return Err(
                "rydshift: `[island]` sets items aside for the island, and the build has not opted in to islands: set `islands = true`"
                    .to_owned(),
            );
        }
        Ok(())
    }
}
