//! Architecture guard tests for the Cargo workspace (M0-04).
//!
//! These tests enforce the dependency rules in `docs/RUST_WORKSPACE_DESIGN.md` §3 and
//! `docs/ARCHITECTURE.md` §4, and the crate list in ADR-0001. They read workspace
//! manifests directly (no external dependencies, no nested Cargo invocation) and expose
//! a pure rule checker so failure behavior is proven with synthetic violations.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// The ten library crates and two binaries fixed by ADR-0001 for Phase 1.
const EXPECTED_MEMBERS: &[&str] = &[
    "veyra-core",
    "veyra-protocol",
    "veyra-engine",
    "veyra-inference",
    "veyra-hardware",
    "veyra-models",
    "veyra-storage",
    "veyra-platform",
    "veyra-host",
    "veyra-client",
    "veyra-hostd",
    "veyra-cli",
];

/// Dependencies that would violate `veyra-core`'s "no I/O-heavy dependency" rule.
const CORE_FORBIDDEN_DEPS: &[&str] = &[
    "tokio", "axum", "hyper", "reqwest", "rusqlite", "wgpu", "sysinfo",
];

#[derive(Debug, Clone, PartialEq, Eq)]
struct MemberInfo {
    name: String,
    deps: BTreeSet<String>,
}

impl MemberInfo {
    fn new(name: &str, deps: &[&str]) -> Self {
        Self {
            name: name.to_owned(),
            deps: deps.iter().map(|dep| (*dep).to_owned()).collect(),
        }
    }

    fn veyra_deps(&self) -> impl Iterator<Item = &str> {
        self.deps
            .iter()
            .filter(|dep| dep.starts_with("veyra-"))
            .map(String::as_str)
    }
}

/// Allowed Veyra dependencies for each ADR-0001 member.
///
/// `veyra-ffi` is a Phase 3 crate and is handled conditionally in [`check_workspace`].
fn allowed_veyra_deps(member: &str) -> Option<&'static [&'static str]> {
    match member {
        "veyra-core" => Some(&[]),
        "veyra-protocol" | "veyra-engine" | "veyra-inference" | "veyra-hardware"
        | "veyra-models" | "veyra-storage" | "veyra-platform" => Some(&["veyra-core"]),
        "veyra-host" => Some(&[
            "veyra-core",
            "veyra-protocol",
            "veyra-engine",
            "veyra-inference",
            "veyra-hardware",
            "veyra-models",
            "veyra-storage",
            "veyra-platform",
        ]),
        "veyra-client" => Some(&["veyra-protocol", "veyra-platform"]),
        "veyra-hostd" => Some(&["veyra-host", "veyra-platform"]),
        // The optional `host-admin` feature (M6-10) may add `veyra-host` for host run/status.
        "veyra-cli" => Some(&["veyra-client", "veyra-host"]),
        _ => None,
    }
}

/// Phase 3 FFI crate boundary: only client + core/protocol DTOs, never host/storage/inference.
const FFI_ALLOWED_DEPS: &[&str] = &["veyra-client", "veyra-core", "veyra-protocol"];

fn check_workspace(members: &[MemberInfo]) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    let mut seen = BTreeSet::new();

    for member in members {
        if !seen.insert(member.name.as_str()) {
            errors.push(format!("duplicate workspace member: {}", member.name));
            continue;
        }

        let allowed = if member.name == "veyra-ffi" {
            Some(FFI_ALLOWED_DEPS)
        } else {
            allowed_veyra_deps(&member.name)
        };
        let Some(allowed) = allowed else {
            errors.push(format!(
                "unknown workspace member (requires ADR-0001 amendment): {}",
                member.name
            ));
            continue;
        };

        for dep in member.veyra_deps() {
            if !allowed.contains(&dep) {
                errors.push(format!(
                    "forbidden Veyra dependency: {} -> {dep}",
                    member.name
                ));
            }
        }

        if member.name == "veyra-core" {
            for banned in CORE_FORBIDDEN_DEPS {
                if member.deps.contains(*banned) {
                    errors.push(format!(
                        "veyra-core must remain dependency-light: forbidden dependency {banned}"
                    ));
                }
            }
        }
    }

    for expected in EXPECTED_MEMBERS {
        if !seen.contains(expected) {
            errors.push(format!("missing expected workspace member: {expected}"));
        }
    }

    if let Err(cycle) = detect_cycle(members) {
        errors.push(cycle);
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn detect_cycle(members: &[MemberInfo]) -> Result<(), String> {
    let by_name: BTreeMap<&str, &MemberInfo> = members
        .iter()
        .map(|member| (member.name.as_str(), member))
        .collect();
    let mut state: BTreeMap<&str, u8> = BTreeMap::new();
    let mut stack: Vec<&str> = Vec::new();

    for member in members {
        if state.get(member.name.as_str()).copied().unwrap_or(0) == 0 {
            visit(member.name.as_str(), &by_name, &mut state, &mut stack)?;
        }
    }
    Ok(())
}

fn visit<'a>(
    node: &'a str,
    by_name: &BTreeMap<&'a str, &'a MemberInfo>,
    state: &mut BTreeMap<&'a str, u8>,
    stack: &mut Vec<&'a str>,
) -> Result<(), String> {
    match state.get(node).copied().unwrap_or(0) {
        1 => {
            stack.push(node);
            return Err(format!("dependency cycle: {}", stack.join(" -> ")));
        }
        2 => return Ok(()),
        _ => {}
    }

    state.insert(node, 1);
    stack.push(node);
    if let Some(member) = by_name.get(node) {
        for dep in member.veyra_deps() {
            if by_name.contains_key(dep) {
                visit(dep, by_name, state, stack)?;
            }
        }
    }
    let _ = stack.pop();
    state.insert(node, 2);
    Ok(())
}

fn strip_comment(line: &str) -> &str {
    let mut in_string = false;
    let mut escaped = false;
    for (index, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' if in_string => escaped = true,
            '"' => in_string = !in_string,
            '#' if !in_string => return &line[..index],
            _ => {}
        }
    }
    line
}

fn is_dependency_section(section: &str) -> bool {
    matches!(
        section,
        "dependencies" | "dev-dependencies" | "build-dependencies"
    ) || (section.starts_with("target.")
        && (section.ends_with(".dependencies")
            || section.ends_with(".dev-dependencies")
            || section.ends_with(".build-dependencies")))
}

fn dependency_table_name(section: &str) -> Option<String> {
    for prefix in ["dependencies.", "dev-dependencies.", "build-dependencies."] {
        if let Some(name) = section.strip_prefix(prefix) {
            return Some(name.trim().trim_matches('"').to_owned());
        }
    }
    for marker in [
        ".dependencies.",
        ".dev-dependencies.",
        ".build-dependencies.",
    ] {
        if let Some((_, name)) = section.rsplit_once(marker) {
            return Some(name.trim().trim_matches('"').to_owned());
        }
    }
    None
}

fn top_level_segments(input: &str) -> Vec<&str> {
    let mut segments = Vec::new();
    let mut start = 0;
    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    for (index, ch) in input.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if in_string {
            match ch {
                '\\' => escaped = true,
                '"' => in_string = false,
                _ => {}
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '{' | '[' | '(' => depth += 1,
            '}' | ']' | ')' => depth = depth.saturating_sub(1),
            ',' if depth == 0 => {
                segments.push(&input[start..index]);
                start = index + 1;
            }
            _ => {}
        }
    }
    segments.push(&input[start..]);
    segments
}

fn package_alias(value: &str) -> Option<String> {
    let inner = value.trim().strip_prefix('{')?.strip_suffix('}')?;
    for segment in top_level_segments(inner) {
        let Some((key, val)) = segment.split_once('=') else {
            continue;
        };
        if key.trim() == "package" {
            let name = val.trim().trim_matches('"');
            if !name.is_empty() {
                return Some(name.to_owned());
            }
        }
    }
    None
}

fn parse_manifest(text: &str) -> Result<(String, BTreeSet<String>), String> {
    let mut section = String::new();
    let mut package_name: Option<String> = None;
    let mut deps = BTreeSet::new();
    let mut dependency_table: Option<String> = None;

    for raw_line in text.lines() {
        let line = strip_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section.clear();
            line[1..line.len() - 1].trim().clone_into(&mut section);
            dependency_table = dependency_table_name(&section);
            if let Some(name) = &dependency_table
                && !name.is_empty()
            {
                deps.insert(name.clone());
            }
            continue;
        }
        if section == "package" {
            if let Some((key, value)) = line.split_once('=')
                && key.trim() == "name"
            {
                package_name = Some(value.trim().trim_matches('"').to_owned());
            }
            continue;
        }
        if dependency_table.is_some()
            && let Some((key, value)) = line.split_once('=')
            && key.trim() == "package"
        {
            let alias = value.trim().trim_matches('"');
            if !alias.is_empty() {
                deps.insert(alias.to_owned());
            }
            continue;
        }
        if is_dependency_section(&section)
            && let Some((key, value)) = line.split_once('=')
        {
            let key = key.trim().trim_matches('"');
            if key == "package" || key.ends_with(".package") {
                let alias = value.trim().trim_matches('"');
                if !alias.is_empty() {
                    deps.insert(alias.to_owned());
                }
            }
            let dep = key.split('.').next().unwrap_or(key);
            if !dep.is_empty() {
                deps.insert(dep.to_owned());
            }
            if let Some(alias) = package_alias(value) {
                deps.insert(alias);
            }
        }
    }

    let name = package_name.ok_or_else(|| "missing [package] name".to_owned())?;
    Ok((name, deps))
}

fn parse_workspace_members(text: &str) -> Option<Vec<String>> {
    let mut section = String::new();
    let mut collecting = false;
    let mut body = String::new();
    for raw_line in text.lines() {
        let line = strip_comment(raw_line).trim();
        if line.starts_with('[') && line.ends_with(']') {
            section.clear();
            line[1..line.len() - 1].trim().clone_into(&mut section);
            if collecting {
                break;
            }
            continue;
        }
        if section == "workspace" {
            if collecting {
                body.push_str(line);
                if line.contains(']') {
                    break;
                }
                continue;
            }
            if let Some((key, value)) = line.split_once('=')
                && key.trim() == "members"
            {
                let value = value.trim();
                let open = value.find('[')?;
                if let Some(close) = value[open..].find(']') {
                    body.push_str(&value[open + 1..open + close]);
                    collecting = true;
                    break;
                }
                body.push_str(&value[open + 1..]);
                collecting = true;
            }
        }
    }
    if !collecting {
        return None;
    }
    let mut members = Vec::new();
    let mut in_string = false;
    let mut escaped = false;
    let mut current = String::new();
    for ch in body.chars() {
        if escaped {
            current.push(ch);
            escaped = false;
            continue;
        }
        if in_string {
            match ch {
                '\\' => escaped = true,
                '"' => {
                    in_string = false;
                    if !current.is_empty() {
                        members.push(std::mem::take(&mut current));
                    }
                }
                _ => current.push(ch),
            }
        } else if ch == '"' {
            in_string = true;
            current.clear();
        }
    }
    Some(members)
}

fn check_root_manifest_text(text: &str) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    let mut section = String::new();
    for raw_line in text.lines() {
        let line = strip_comment(raw_line).trim();
        if line.starts_with('[') && line.ends_with(']') {
            section.clear();
            line[1..line.len() - 1].trim().clone_into(&mut section);
            if section.starts_with("patch")
                || section.starts_with("replace")
                || section.starts_with("source")
            {
                errors.push(format!(
                    "root manifest uses forbidden override section [{section}]"
                ));
            }
        }
    }

    match parse_workspace_members(text) {
        Some(members) => {
            let expected: BTreeSet<&str> = ["crates/*", "apps/veyra-hostd", "apps/veyra-cli"]
                .into_iter()
                .collect();
            let actual: BTreeSet<&str> = members.iter().map(String::as_str).collect();
            if actual != expected {
                errors.push(format!(
                    "workspace members must match the ADR-0001 layout; found {members:?}"
                ));
            }
        }
        None => errors.push("root manifest is missing the [workspace] members array".to_owned()),
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

fn workspace_dependency_aliases(root_manifest: &str) -> BTreeMap<String, String> {
    let mut aliases = BTreeMap::new();
    let mut section = String::new();
    for raw_line in root_manifest.lines() {
        let line = strip_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section.clear();
            line[1..line.len() - 1].trim().clone_into(&mut section);
            if let Some(alias_key) = section.strip_prefix("workspace.dependencies.") {
                let alias_key = alias_key.trim().trim_matches('"').to_owned();
                aliases.entry(alias_key).or_default();
            }
            continue;
        }
        if let Some(alias_key) = section.strip_prefix("workspace.dependencies.") {
            if let Some((key, value)) = line.split_once('=')
                && key.trim() == "package"
            {
                let alias = value.trim().trim_matches('"');
                if !alias.is_empty() {
                    aliases.insert(
                        alias_key.trim().trim_matches('"').to_owned(),
                        alias.to_owned(),
                    );
                }
            }
        } else if section == "workspace.dependencies"
            && let Some((key, value)) = line.split_once('=')
        {
            let key = key.trim().trim_matches('"');
            if key == "package" || key.ends_with(".package") {
                continue;
            }
            if let Some(alias) = package_alias(value) {
                aliases.insert(key.to_owned(), alias);
            }
        }
    }
    aliases.retain(|_, value| !value.is_empty());
    aliases
}

fn collect_members(root: &Path) -> Result<Vec<MemberInfo>, String> {
    let root_manifest = fs::read_to_string(root.join("Cargo.toml"))
        .map_err(|error| format!("failed to read root Cargo.toml: {error}"))?;
    let aliases = workspace_dependency_aliases(&root_manifest);

    let mut manifests = Vec::new();
    for base in ["crates", "apps"] {
        let directory = root.join(base);
        let entries = fs::read_dir(&directory)
            .map_err(|error| format!("failed to read {}: {error}", directory.display()))?;
        for entry in entries {
            let entry =
                entry.map_err(|error| format!("failed to read directory entry: {error}"))?;
            let manifest = entry.path().join("Cargo.toml");
            if manifest.is_file() {
                manifests.push(manifest);
            }
        }
    }
    manifests.sort();

    let mut members = Vec::new();
    for manifest in manifests {
        let text = fs::read_to_string(&manifest)
            .map_err(|error| format!("failed to read {}: {error}", manifest.display()))?;
        let (name, mut deps) =
            parse_manifest(&text).map_err(|error| format!("{}: {error}", manifest.display()))?;
        loop {
            let declared: Vec<String> = deps.iter().cloned().collect();
            let mut changed = false;
            for dep in declared {
                if let Some(alias) = aliases.get(&dep)
                    && deps.insert(alias.clone())
                {
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        members.push(MemberInfo { name, deps });
    }
    Ok(members)
}

fn valid_members() -> Vec<MemberInfo> {
    vec![
        MemberInfo::new("veyra-core", &[]),
        MemberInfo::new("veyra-protocol", &["veyra-core"]),
        MemberInfo::new("veyra-engine", &["veyra-core"]),
        MemberInfo::new("veyra-inference", &["veyra-core"]),
        MemberInfo::new("veyra-hardware", &["veyra-core"]),
        MemberInfo::new("veyra-models", &["veyra-core"]),
        MemberInfo::new("veyra-storage", &["veyra-core"]),
        MemberInfo::new("veyra-platform", &["veyra-core"]),
        MemberInfo::new(
            "veyra-host",
            &[
                "veyra-core",
                "veyra-protocol",
                "veyra-engine",
                "veyra-inference",
                "veyra-hardware",
                "veyra-models",
                "veyra-storage",
                "veyra-platform",
            ],
        ),
        MemberInfo::new("veyra-client", &["veyra-protocol", "veyra-platform"]),
        MemberInfo::new("veyra-hostd", &["veyra-host", "veyra-platform"]),
        MemberInfo::new("veyra-cli", &["veyra-client"]),
    ]
}

fn with_extra_dep(target: &str, dep: &str) -> Vec<MemberInfo> {
    let mut members = valid_members();
    if let Some(member) = members.iter_mut().find(|member| member.name == target) {
        member.deps.insert(dep.to_owned());
    }
    members
}

#[test]
fn real_workspace_obeys_architecture_rules() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates directory")
        .parent()
        .expect("workspace root");
    let root_manifest =
        fs::read_to_string(root.join("Cargo.toml")).expect("root Cargo.toml must be readable");
    if let Err(errors) = check_root_manifest_text(&root_manifest) {
        panic!("root manifest violations:\n{}", errors.join("\n"));
    }
    let members = collect_members(root).expect("workspace manifests must parse");

    if let Err(errors) = check_workspace(&members) {
        panic!("architecture violations:\n{}", errors.join("\n"));
    }

    let names: BTreeSet<&str> = members.iter().map(|member| member.name.as_str()).collect();
    for expected in EXPECTED_MEMBERS {
        assert!(names.contains(expected), "missing member {expected}");
    }
    assert!(!names.contains("veyra-ffi"), "veyra-ffi is a Phase 3 crate");
}

#[test]
fn valid_synthetic_workspace_passes() {
    assert!(check_workspace(&valid_members()).is_ok());
}

#[test]
fn engine_may_only_depend_on_core() {
    for forbidden in [
        "veyra-storage",
        "veyra-inference",
        "veyra-host",
        "veyra-models",
    ] {
        let errors = check_workspace(&with_extra_dep("veyra-engine", forbidden))
            .expect_err("engine violation must fail");
        assert!(
            errors
                .iter()
                .any(|error| error.contains("forbidden Veyra dependency: veyra-engine")),
            "unexpected errors: {errors:?}"
        );
    }
}

#[test]
fn client_may_not_depend_on_host_storage_or_inference() {
    for forbidden in ["veyra-host", "veyra-storage", "veyra-inference"] {
        let errors = check_workspace(&with_extra_dep("veyra-client", forbidden))
            .expect_err("client violation must fail");
        assert!(
            errors
                .iter()
                .any(|error| error.contains("forbidden Veyra dependency: veyra-client")),
            "unexpected errors: {errors:?}"
        );
    }
}

#[test]
fn models_may_not_depend_on_hardware_or_inference() {
    for forbidden in ["veyra-hardware", "veyra-inference"] {
        let errors = check_workspace(&with_extra_dep("veyra-models", forbidden))
            .expect_err("models violation must fail");
        assert!(
            errors
                .iter()
                .any(|error| error.contains("forbidden Veyra dependency: veyra-models")),
            "unexpected errors: {errors:?}"
        );
    }
}

#[test]
fn core_has_no_veyra_or_heavy_dependencies() {
    let errors = check_workspace(&with_extra_dep("veyra-core", "veyra-protocol"))
        .expect_err("core Veyra dependency must fail");
    assert!(
        errors
            .iter()
            .any(|error| error.contains("veyra-core -> veyra-protocol"))
    );

    let errors = check_workspace(&with_extra_dep("veyra-core", "tokio"))
        .expect_err("core heavy dependency must fail");
    assert!(
        errors
            .iter()
            .any(|error| error.contains("forbidden dependency tokio"))
    );
}

#[test]
fn dependency_cycles_are_rejected() {
    let mut members = valid_members();
    for member in &mut members {
        if member.name == "veyra-engine" {
            member.deps.insert("veyra-protocol".to_owned());
        }
        if member.name == "veyra-protocol" {
            member.deps.insert("veyra-engine".to_owned());
        }
    }
    let errors = check_workspace(&members).expect_err("cycle must fail");
    assert!(
        errors
            .iter()
            .any(|error| error.contains("dependency cycle")),
        "unexpected errors: {errors:?}"
    );
}

#[test]
fn ffi_boundary_is_enforced_when_crate_exists() {
    let mut members = valid_members();
    members.push(MemberInfo::new(
        "veyra-ffi",
        &["veyra-client", "veyra-core", "veyra-protocol"],
    ));
    assert!(check_workspace(&members).is_ok());

    let mut members = valid_members();
    members.push(MemberInfo::new("veyra-ffi", &["veyra-host"]));
    let errors = check_workspace(&members).expect_err("ffi violation must fail");
    assert!(
        errors
            .iter()
            .any(|error| error.contains("forbidden Veyra dependency: veyra-ffi -> veyra-host")),
        "unexpected errors: {errors:?}"
    );
}

#[test]
fn cli_may_use_client_and_optional_host_only() {
    let mut members = valid_members();
    if let Some(cli) = members.iter_mut().find(|member| member.name == "veyra-cli") {
        cli.deps.insert("veyra-host".to_owned());
    }
    assert!(check_workspace(&members).is_ok());

    for forbidden in ["veyra-storage", "veyra-inference", "veyra-protocol"] {
        let errors = check_workspace(&with_extra_dep("veyra-cli", forbidden))
            .expect_err("cli forbidden dependency must fail");
        assert!(
            errors
                .iter()
                .any(|error| error.contains("forbidden Veyra dependency: veyra-cli")),
            "unexpected errors: {errors:?}"
        );
    }
}

#[test]
fn unknown_members_and_missing_members_are_rejected() {
    let mut members = valid_members();
    members.push(MemberInfo::new("veyra-plugin", &[]));
    let errors = check_workspace(&members).expect_err("unknown member must fail");
    assert!(
        errors
            .iter()
            .any(|error| error.contains("unknown workspace member"))
    );

    let mut members = valid_members();
    members.retain(|member| member.name != "veyra-client");
    let errors = check_workspace(&members).expect_err("missing member must fail");
    assert!(
        errors
            .iter()
            .any(|error| error.contains("missing expected workspace member: veyra-client"))
    );
}

#[test]
fn manifest_parser_handles_dependency_sections() {
    let manifest = r#"
[package]
name = "veyra-example"
version = "0.1.0"

[dependencies]
veyra-core.workspace = true
serde = { version = "1", features = ["derive"] }

[dev-dependencies]
veyra-storage = { path = "../veyra-storage" }

[target.'cfg(unix)'.dependencies]
veyra-platform = { workspace = true }

[build-dependencies.veyra-inference]
path = "../veyra-inference"
"#;
    let (name, deps) = parse_manifest(manifest).expect("manifest must parse");
    assert_eq!(name, "veyra-example");
    let expected: BTreeSet<String> = [
        "veyra-core",
        "serde",
        "veyra-storage",
        "veyra-platform",
        "veyra-inference",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    assert_eq!(deps, expected);
}

#[test]
fn manifest_parser_detects_package_aliases() {
    let manifest = r#"
[package]
name = "veyra-engine"

[dependencies]
renamed = { package = "veyra-host", path = "../veyra-host" }

[dev-dependencies.alias]
package = "veyra-storage"

[target.'cfg(unix)'.dependencies]
sneaky.package = "veyra-inference"
"#;
    let (_, deps) = parse_manifest(manifest).expect("manifest must parse");
    assert!(deps.contains("veyra-host"));
    assert!(deps.contains("veyra-storage"));
    assert!(deps.contains("veyra-inference"));
}

#[test]
fn root_manifest_rejects_patch_and_unexpected_members() {
    let valid = r#"
[workspace]
resolver = "3"
members = ["crates/*", "apps/veyra-hostd", "apps/veyra-cli"]
"#;
    assert!(check_root_manifest_text(valid).is_ok());

    let patched = format!("{valid}\n[patch.crates-io]\nfoo = {{ path = \"foo\" }}\n");
    let errors = check_root_manifest_text(&patched).expect_err("patch section must fail");
    assert!(
        errors
            .iter()
            .any(|error| error.contains("forbidden override section"))
    );

    let extra_member = r#"
[workspace]
members = ["crates/*", "apps/veyra-hostd", "apps/veyra-cli", "extra/plugin"]
"#;
    let errors = check_root_manifest_text(extra_member).expect_err("extra member must fail");
    assert!(
        errors
            .iter()
            .any(|error| error.contains("workspace members must match"))
    );

    let source_override =
        format!("{valid}\n[source.crates-io]\nreplace-with = \"vendored-sources\"\n");
    let errors = check_root_manifest_text(&source_override).expect_err("source override must fail");
    assert!(
        errors
            .iter()
            .any(|error| error.contains("forbidden override section"))
    );

    let commented = r#"
# members are listed below
[workspace]
members = [
  "crates/*",
  "apps/veyra-hostd",
  "apps/veyra-cli",
]
"#;
    assert!(check_root_manifest_text(commented).is_ok());
}

#[test]
fn workspace_dependency_aliases_are_resolved() {
    let root = r#"
[workspace.dependencies]
veyra-host = { path = "crates/veyra-host" }
sneaky = { package = "veyra-storage", path = "crates/veyra-storage" }

[workspace.dependencies.sneaky2]
package = "veyra-host"
"#;
    let aliases = workspace_dependency_aliases(root);
    assert_eq!(
        aliases.get("sneaky").map(String::as_str),
        Some("veyra-storage")
    );
    assert_eq!(
        aliases.get("sneaky2").map(String::as_str),
        Some("veyra-host")
    );
    assert!(!aliases.contains_key("veyra-host"));
}
