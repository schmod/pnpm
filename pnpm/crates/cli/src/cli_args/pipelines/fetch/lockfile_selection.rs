//! Adapt [`select_lockfile_importer_dirs`] into an [`InstallFamilySelection`]
//! for a filtered shared-lockfile `pnpm fetch`.

use super::super::{
    InstallFamilySelection,
    selection::install_targets,
};
use crate::cli_args::recursive::{
    SelectedLockfileImporters,
    select_lockfile_importer_dirs,
};
use indexmap::IndexMap;
use pnpm_config::Config;
use pnpm_lockfile::Lockfile;
use pnpm_reporter::{
    LogEvent,
    LogLevel,
    Reporter,
    ScopeLog,
};
use std::{
    collections::HashSet,
    path::{
        Path,
        PathBuf,
    },
    sync::Arc,
};

pub(super) fn select_lockfile_importers<Rep: Reporter>(
    lockfile: &Lockfile,
    config: &Config,
    prefix: &Path,
    manifest_path: &Path,
) -> miette::Result<InstallFamilySelection> {
    let lockfile_dir = config.lockfile_dir_for(prefix);
    let workspace_root = config.workspace_dir.as_deref().unwrap_or(lockfile_dir);
    let SelectedLockfileImporters {
        projects,
        selected_dirs: ordered_dirs,
        total_importers,
    } = select_lockfile_importer_dirs::<Rep>(lockfile, config, prefix, lockfile_dir)?;

    let selected_dirs: HashSet<PathBuf> = ordered_dirs.iter().cloned().collect();
    Rep::emit(&LogEvent::Scope(ScopeLog {
        level: LogLevel::Debug,
        selected: selected_dirs.len(),
        total: Some(total_importers),
        workspace_prefix: Some(workspace_root.to_string_lossy().into_owned()),
    }));

    let install = install_targets(&selected_dirs, &projects, workspace_root, (config, prefix))?;
    let project_dependencies = ordered_dirs
        .iter()
        .map(|dir| (dir.clone(), Vec::new()))
        .collect::<IndexMap<_, _>>();
    Ok(InstallFamilySelection {
        workspace_root: workspace_root.to_path_buf(),
        projects,
        project_dependencies,
        ordered_dirs,
        selected_dirs: Arc::new(selected_dirs),
        install,
        active_manifest_is_standin: !manifest_path.is_file(),
        workspace_cycles: None,
    })
}
