//! Exercises project-key precedence and map matching across path conventions.

use super::*;
use codex_protocol::config_types::TrustLevel;
use pretty_assertions::assert_eq;

fn config_with_projects(entries: &[(&str, Option<TrustLevel>)]) -> ConfigToml {
    ConfigToml {
        projects: Some(
            entries
                .iter()
                .map(|(key, trust_level)| {
                    (
                        key.to_string(),
                        ProjectConfig {
                            trust_level: *trust_level,
                        },
                    )
                })
                .collect(),
        ),
        ..Default::default()
    }
}

fn assert_lookup_order(lookup: &ProjectTrustLookup, entries: &[(&str, Option<TrustLevel>)]) {
    let mut config = config_with_projects(entries);
    for (key, trust_level) in entries {
        assert_eq!(
            config.get_active_project_for_lookup(lookup),
            Some(ProjectConfig {
                trust_level: *trust_level
            }),
        );
        config.projects.as_mut().unwrap().remove(*key);
    }
    assert_eq!(config.get_active_project_for_lookup(lookup), None);
    assert_eq!(
        ConfigToml::default().get_active_project_for_lookup(lookup),
        None
    );
}

#[test]
fn posix_lookup_preserves_cwd_root_alias_order_and_case() {
    let lookup = ProjectTrustLookup::from_paths(
        PathConvention::Posix,
        ProjectTrustPath {
            original: "/alias/src".into(),
            canonical: Some("/repo/src".into()),
        },
        Some(ProjectTrustPath {
            original: "/alias".into(),
            canonical: Some("/repo".into()),
        }),
    );
    assert_lookup_order(
        &lookup,
        &[
            ("/repo/src", None),
            ("/alias/src", Some(TrustLevel::Trusted)),
            ("/repo", Some(TrustLevel::Untrusted)),
            ("/alias", Some(TrustLevel::Trusted)),
        ],
    );
    assert_eq!(
        config_with_projects(&[("/Repo/src", Some(TrustLevel::Trusted))])
            .get_active_project_for_lookup(&lookup),
        None,
    );
}

#[test]
fn windows_prefers_exact_normalized_key_then_sorted_aliases() {
    let lookup = ProjectTrustLookup::from_paths(
        PathConvention::Windows,
        ProjectTrustPath {
            original: r"C:\Repo".into(),
            canonical: None,
        },
        /*repo_root*/ None,
    );
    assert_lookup_order(
        &lookup,
        &[
            (r"c:\repo", Some(TrustLevel::Trusted)),
            (r"C:\REPO", Some(TrustLevel::Untrusted)),
            (r"C:\Repo", Some(TrustLevel::Trusted)),
        ],
    );
}

#[cfg(windows)]
#[test]
fn native_project_lookup_preserves_untrusted_verbatim_cwd() {
    let directory = tempfile::tempdir().expect("temporary synthetic project");
    let cwd = std::fs::canonicalize(directory.path()).expect("verbatim cwd");
    let key = crate::loader::project_trust_key(directory.path());
    let config = config_with_projects(&[(&key, Some(TrustLevel::Untrusted))]);

    assert_eq!(
        config.get_active_project(&cwd, None),
        Some(ProjectConfig {
            trust_level: Some(TrustLevel::Untrusted),
        }),
    );
}

#[cfg(windows)]
#[test]
fn native_project_lookup_preserves_explicit_none_before_repo_trust() {
    let directory = tempfile::tempdir().expect("temporary synthetic repository");
    let child = directory.path().join("project");
    std::fs::create_dir(&child).expect("synthetic child project");
    let cwd = std::fs::canonicalize(&child).expect("verbatim child cwd");
    let root = std::fs::canonicalize(directory.path()).expect("verbatim root");
    let child_key = crate::loader::project_trust_key(&child);
    let root_key = crate::loader::project_trust_key(directory.path());
    let config =
        config_with_projects(&[(&child_key, None), (&root_key, Some(TrustLevel::Trusted))]);

    assert_eq!(
        config.get_active_project(&cwd, Some(&root)),
        Some(ProjectConfig { trust_level: None }),
    );
}

#[cfg(windows)]
#[test]
fn native_project_lookup_finds_verbatim_only_key_from_ordinary_cwd() {
    let directory = tempfile::tempdir().expect("temporary synthetic project");
    let (cwd, canonical) = native_project_spellings(directory.path());
    let config = config_with_projects(&[(&canonical, Some(TrustLevel::Untrusted))]);

    assert_eq!(
        config.get_active_project(&cwd, None),
        Some(ProjectConfig {
            trust_level: Some(TrustLevel::Untrusted),
        }),
    );
}

#[cfg(windows)]
#[test]
fn native_project_lookup_prefers_verbatim_untrusted_over_simplified_trusted() {
    let directory = tempfile::tempdir().expect("temporary synthetic project");
    let (cwd, canonical) = native_project_spellings(directory.path());
    let simplified = cwd.to_string_lossy();
    let config = config_with_projects(&[
        (&canonical, Some(TrustLevel::Untrusted)),
        (&simplified, Some(TrustLevel::Trusted)),
    ]);

    assert_eq!(
        config.get_active_project(&cwd, None),
        Some(ProjectConfig {
            trust_level: Some(TrustLevel::Untrusted),
        }),
    );
}

#[cfg(windows)]
#[test]
fn native_project_lookup_prefers_verbatim_explicit_none_over_trusted_alias_and_repo() {
    let directory = tempfile::tempdir().expect("temporary synthetic repository");
    let (root, _) = native_project_spellings(directory.path());
    let root_key = crate::loader::project_trust_key(&root);
    let child = root.join("project");
    std::fs::create_dir(&child).expect("synthetic child project");
    let (cwd, canonical) = native_project_spellings(&child);
    let simplified = cwd.to_string_lossy();
    let mut config = config_with_projects(&[
        (&canonical, None),
        (&simplified, Some(TrustLevel::Trusted)),
        (&root_key, Some(TrustLevel::Trusted)),
    ]);
    let expected = Some(ProjectConfig { trust_level: None });

    assert_eq!(config.get_active_project(&cwd, Some(&root)), expected);
    config
        .projects
        .as_mut()
        .expect("fixture projects")
        .remove(&*simplified);
    assert_eq!(config.get_active_project(&cwd, Some(&root)), expected);
    config
        .projects
        .as_mut()
        .expect("fixture projects")
        .remove(&canonical);
    assert_eq!(
        config.get_active_project(&cwd, Some(&root)),
        Some(ProjectConfig {
            trust_level: Some(TrustLevel::Trusted),
        }),
    );
}

#[cfg(windows)]
fn native_project_spellings(path: &Path) -> (std::path::PathBuf, String) {
    let canonical = std::fs::canonicalize(path).expect("verbatim synthetic project path");
    let ordinary = dunce::simplified(&canonical);
    assert!(
        ordinary != canonical.as_path(),
        "fixture requires distinct ordinary and verbatim Windows spellings"
    );
    (
        ordinary.to_path_buf(),
        canonical.to_string_lossy().into_owned(),
    )
}

#[cfg(windows)]
#[test]
fn native_project_lookup_does_not_match_a_sibling_directory() {
    let directory = tempfile::tempdir().expect("temporary synthetic parent");
    let project = directory.path().join("project");
    let sibling = directory.path().join("project-other");
    std::fs::create_dir(&project).expect("synthetic project");
    std::fs::create_dir(&sibling).expect("synthetic sibling");
    let key = crate::loader::project_trust_key(&project);
    let config = config_with_projects(&[(&key, Some(TrustLevel::Trusted))]);
    let cwd = std::fs::canonicalize(&sibling).expect("verbatim sibling cwd");

    assert_eq!(config.get_active_project(&cwd, None), None);
}
