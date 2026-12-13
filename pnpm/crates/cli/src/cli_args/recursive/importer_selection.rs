//! Which lockfile importers a lockfile-driven command (`audit`, `sbom`)
//! covers under `--filter`, `--filter-prod`, or `--workspace-root`.

use super::{
    AutoExcludeRoot,
    discover_workspace_projects,
    select_lockfile_importer_dirs,
    select_recursive_projects,
    selected_importer_ids,
};
use crate::cli_args::reporter::CliReporter;
use pnpm_config::Config;
use pnpm_deps_restorer::importer_root_dir;
use pnpm_fs::lexical_normalize;
use pnpm_lockfile::Lockfile;
use pnpm_workspace::{
    Project,
    importer_id_from_root_dir,
};
use std::{
    collections::HashSet,
    path::{
        Path,
        PathBuf,
    },
};

/// Whether the run asked for a subset of the workspace: any `--filter` /
/// `--filter-prod` selector, or `--workspace-root`. Without one, a
/// lockfile-driven command covers every importer in the lockfile.
pub fn selectors_narrow_the_run(config: &Config) -> bool {
    !config.filter.is_empty() || !config.filter_prod.is_empty() || config.workspace_root
}

/// The lockfile importer ids of the workspace projects the run's selectors
/// selected, for a command invoked in `project_dir` whose lockfile lives in
/// `lockfile_dir`.
///
/// When every importer in `lockfile` has a manifest on disk (or no lockfile is
/// loaded), selection runs against the discovered workspace manifests so a
/// selected project missing from the lockfile still surfaces as an error. When
/// any lockfile importer is absent from disk, path and graph selectors resolve
/// directly against `lockfile`.
pub fn selected_workspace_importer_ids(
    config: &Config,
    project_dir: &Path,
    lockfile_dir: &Path,
    lockfile: Option<&Lockfile>,
) -> miette::Result<HashSet<String>> {
    let workspace_root = config.workspace_dir.as_deref().unwrap_or(project_dir);
    let (projects, _) = discover_workspace_projects(workspace_root, config)?;
    if let Some(lockfile) = lockfile
        && lockfile_has_missing_manifests(lockfile, lockfile_dir, &projects)
    {
        let selected = select_lockfile_importer_dirs::<CliReporter>(
            lockfile,
            config,
            project_dir,
            lockfile_dir,
        )?;
        return Ok(selected.selected_dirs
            .iter()
            .map(|dir| importer_id_from_root_dir(lockfile_dir, dir))
            .collect());
    }
    let selection =
        select_recursive_projects(&projects, config, project_dir, AutoExcludeRoot::Disabled)?;
    Ok(selected_importer_ids(&selection, lockfile_dir).into_iter().collect())
}

fn lockfile_has_missing_manifests(
    lockfile: &Lockfile,
    lockfile_dir: &Path,
    projects: &[Project],
) -> bool {
    let on_disk: HashSet<PathBuf> = projects
        .iter()
        .map(|project| lexical_normalize(&project.root_dir))
        .collect();
    lockfile.importers
        .keys()
        .any(|importer_id| {
            !on_disk.contains(&lexical_normalize(&importer_root_dir(lockfile_dir, importer_id)))
        })
}
