//! Portable per-user host directory resolution.
//!
//! [`Paths`] resolves config, data, cache, state, logs and model directories without
//! reading secrets or mutating the process environment. Resolution uses platform
//! conventions:
//!
//! - Linux: `XDG_CONFIG_HOME`, `XDG_DATA_HOME`, `XDG_CACHE_HOME` and `XDG_STATE_HOME`
//!   with `$HOME/.config`, `$HOME/.local/share`, `$HOME/.cache` and
//!   `$HOME/.local/state` fallbacks. Relative or empty XDG values are ignored per the
//!   XDG base-directory specification. Logs live under state and models under data.
//! - Windows: `%APPDATA%\Veyra` for config and `%LOCALAPPDATA%\Veyra` subdirectories for
//!   data, cache, state and logs; models live under data. When one of those variables is
//!   unset or empty, `%USERPROFILE%\AppData\Roaming` or `%USERPROFILE%\AppData\Local`
//!   is used.
//! - macOS: `~/Library/Application Support/Veyra` subdirectories for config, data and
//!   state, `~/Library/Caches/Veyra` for cache, `~/Library/Logs/Veyra` for logs, and
//!   models under data.
//!
//! Required roots must be non-empty and absolute. Tests can inject a deterministic
//! environment with [`Paths::resolve_with_env`] or an explicit root with
//! [`Paths::from_root`] without mutating global environment variables.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use veyra_core::error::PlatformError;

use crate::os_info::{OsFamily, detect_os_family};

const LINUX_APP_DIR: &str = "veyra";
const WINDOWS_APP_DIR: &str = "Veyra";
const MACOS_APP_DIR: &str = "Veyra";

/// Resolved per-user host directories for Veyra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paths {
    config: PathBuf,
    data: PathBuf,
    cache: PathBuf,
    state: PathBuf,
    logs: PathBuf,
    models: PathBuf,
}

impl Paths {
    /// Resolves paths using the current process environment and detected OS family.
    ///
    /// # Errors
    ///
    /// Returns [`PlatformError`] when a required environment variable is missing or
    /// invalid, or when the current OS family is unsupported.
    pub fn resolve() -> Result<Self, PlatformError> {
        Self::resolve_with_env(|key| std::env::var_os(key))
    }

    /// Resolves paths for the detected OS family using an injected environment reader.
    ///
    /// This does not read or mutate the process environment. Pass `|key| ...` to supply
    /// deterministic values in tests.
    ///
    /// # Errors
    ///
    /// Returns [`PlatformError`] when a required environment variable is missing or
    /// invalid, or when the current OS family is unsupported.
    pub fn resolve_with_env<F>(get_env: F) -> Result<Self, PlatformError>
    where
        F: Fn(&str) -> Option<OsString>,
    {
        resolve_for_family(detect_os_family(), &get_env)
    }

    /// Builds a deterministic layout rooted at an explicit absolute directory.
    ///
    /// Layout: `<root>/config`, `<root>/data`, `<root>/cache`, `<root>/state`,
    /// `<root>/logs` and `<root>/data/models`.
    ///
    /// # Errors
    ///
    /// Returns [`PlatformError::Invalid`] when `root` is empty or relative.
    pub fn from_root(root: impl AsRef<Path>) -> Result<Self, PlatformError> {
        let root = root.as_ref();
        validate_absolute_root(root, "root")?;
        let data = root.join("data");
        Ok(Self {
            config: root.join("config"),
            models: data.join("models"),
            data,
            cache: root.join("cache"),
            state: root.join("state"),
            logs: root.join("logs"),
        })
    }

    /// Returns the configuration directory.
    #[must_use]
    pub fn config_dir(&self) -> PathBuf {
        self.config.clone()
    }

    /// Returns the application data directory.
    #[must_use]
    pub fn data_dir(&self) -> PathBuf {
        self.data.clone()
    }

    /// Returns the cache directory.
    #[must_use]
    pub fn cache_dir(&self) -> PathBuf {
        self.cache.clone()
    }

    /// Returns the application state directory.
    #[must_use]
    pub fn state_dir(&self) -> PathBuf {
        self.state.clone()
    }

    /// Returns the log directory.
    #[must_use]
    pub fn logs_dir(&self) -> PathBuf {
        self.logs.clone()
    }

    /// Returns the model store directory (always under the data directory).
    #[must_use]
    pub fn models_dir(&self) -> PathBuf {
        self.models.clone()
    }

    /// Returns the default directory for the D-15 passphrase-wrapped secret-store
    /// fallback.
    ///
    /// The directory lives under the application state directory, not under the
    /// data directory containing the `SQLite` database; `FileFallbackSecretStore`
    /// creates/verifies the `secrets` directory itself as owner-only `0700`. It
    /// must be excluded from data exports, standard backups and model exports
    /// (D-22 identity restoration is distinct from data restoration).
    #[must_use]
    pub fn secret_fallback_dir(&self) -> PathBuf {
        self.state.join("secrets")
    }
}

fn resolve_for_family<F>(family: OsFamily, get_env: &F) -> Result<Paths, PlatformError>
where
    F: Fn(&str) -> Option<OsString> + ?Sized,
{
    match family {
        OsFamily::Linux => resolve_linux(get_env),
        OsFamily::Windows => resolve_windows(get_env),
        OsFamily::MacOs => resolve_macos(get_env),
        OsFamily::Android | OsFamily::Ios | OsFamily::Other => Err(PlatformError::Unsupported(
            "platform path conventions are not implemented for this OS".to_owned(),
        )),
    }
}

fn resolve_linux<F>(get_env: &F) -> Result<Paths, PlatformError>
where
    F: Fn(&str) -> Option<OsString> + ?Sized,
{
    let home = required_absolute_env(get_env, "HOME")?;
    let config_root = xdg_base(get_env, "XDG_CONFIG_HOME", &home.join(".config"));
    let data_root = xdg_base(get_env, "XDG_DATA_HOME", &home.join(".local/share"));
    let cache_root = xdg_base(get_env, "XDG_CACHE_HOME", &home.join(".cache"));
    let state_root = xdg_base(get_env, "XDG_STATE_HOME", &home.join(".local/state"));
    let config = config_root.join(LINUX_APP_DIR);
    let data = data_root.join(LINUX_APP_DIR);
    let cache = cache_root.join(LINUX_APP_DIR);
    let state = state_root.join(LINUX_APP_DIR);
    let logs = state.join("logs");
    let models = data.join("models");
    Ok(Paths {
        config,
        data,
        cache,
        state,
        logs,
        models,
    })
}

fn resolve_windows<F>(get_env: &F) -> Result<Paths, PlatformError>
where
    F: Fn(&str) -> Option<OsString> + ?Sized,
{
    let roaming = windows_base_dir(get_env, "APPDATA", "Roaming")?;
    let local = windows_base_dir(get_env, "LOCALAPPDATA", "Local")?;
    let local_app = local.join(WINDOWS_APP_DIR);
    let data = local_app.join("data");
    let config = roaming.join(WINDOWS_APP_DIR);
    let cache = local_app.join("cache");
    let state = local_app.join("state");
    let logs = local_app.join("logs");
    let models = data.join("models");
    Ok(Paths {
        config,
        data,
        cache,
        state,
        logs,
        models,
    })
}

fn resolve_macos<F>(get_env: &F) -> Result<Paths, PlatformError>
where
    F: Fn(&str) -> Option<OsString> + ?Sized,
{
    let home = required_absolute_env(get_env, "HOME")?;
    let app_support = home
        .join("Library")
        .join("Application Support")
        .join(MACOS_APP_DIR);
    let config = app_support.join("config");
    let data = app_support.join("data");
    let state = app_support.join("state");
    let cache = home.join("Library").join("Caches").join(MACOS_APP_DIR);
    let logs = home.join("Library").join("Logs").join(MACOS_APP_DIR);
    let models = data.join("models");
    Ok(Paths {
        config,
        data,
        cache,
        state,
        logs,
        models,
    })
}

fn required_absolute_env<F>(get_env: &F, key: &str) -> Result<PathBuf, PlatformError>
where
    F: Fn(&str) -> Option<OsString> + ?Sized,
{
    let Some(value) = get_env(key) else {
        return Err(PlatformError::Unavailable(format!("{key} is not set")));
    };
    let path = PathBuf::from(value);
    validate_absolute_root(&path, key)?;
    Ok(path)
}

fn windows_base_dir<F>(
    get_env: &F,
    key: &str,
    profile_subdir: &str,
) -> Result<PathBuf, PlatformError>
where
    F: Fn(&str) -> Option<OsString> + ?Sized,
{
    if let Some(value) = get_env(key)
        && !value.is_empty()
    {
        let path = PathBuf::from(value);
        validate_absolute_root(&path, key)?;
        return Ok(path);
    }
    let Some(profile) = get_env("USERPROFILE") else {
        return Err(PlatformError::Unavailable(format!("{key} is not set")));
    };
    let profile = PathBuf::from(profile);
    validate_absolute_root(&profile, "USERPROFILE")?;
    Ok(profile.join("AppData").join(profile_subdir))
}

fn xdg_base<F>(get_env: &F, key: &str, fallback: &Path) -> PathBuf
where
    F: Fn(&str) -> Option<OsString> + ?Sized,
{
    get_env(key)
        .map(PathBuf::from)
        .filter(|path| !path.as_os_str().is_empty() && path.is_absolute())
        .unwrap_or_else(|| fallback.to_path_buf())
}

fn validate_absolute_root(value: &Path, label: &str) -> Result<(), PlatformError> {
    if value.as_os_str().is_empty() {
        return Err(PlatformError::Invalid(format!("{label} must not be empty")));
    }
    if !value.is_absolute() {
        return Err(PlatformError::Invalid(format!(
            "{label} must be an absolute path"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;
    use std::path::Path;

    use veyra_core::error::PlatformError;

    use super::{Paths, resolve_for_family};
    use crate::os_info::OsFamily;

    #[test]
    fn from_root_builds_deterministic_layout() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path();
        let paths = Paths::from_root(root).expect("absolute tempdir root");
        assert_eq!(paths.config_dir(), root.join("config"));
        assert_eq!(paths.data_dir(), root.join("data"));
        assert_eq!(paths.cache_dir(), root.join("cache"));
        assert_eq!(paths.state_dir(), root.join("state"));
        assert_eq!(paths.logs_dir(), root.join("logs"));
        assert_eq!(paths.models_dir(), root.join("data").join("models"));
        assert!(paths.models_dir().starts_with(paths.data_dir()));
        assert!(paths.config_dir().starts_with(root));
    }

    #[test]
    fn from_root_rejects_empty_and_relative_roots() {
        assert!(matches!(
            Paths::from_root(""),
            Err(PlatformError::Invalid(_))
        ));
        for relative in ["relative", ".", "a/b"] {
            assert!(matches!(
                Paths::from_root(Path::new(relative)),
                Err(PlatformError::Invalid(_))
            ));
        }
    }

    #[test]
    fn linux_conventions_use_xdg_with_fallbacks() {
        let dir = tempfile::tempdir().expect("tempdir");
        let base = dir.path();
        let home = base.join("home");
        let xdg_config = base.join("xdg-config");
        let xdg_data = base.join("xdg-data");
        let xdg_cache = base.join("xdg-cache");
        let xdg_state = base.join("xdg-state");
        let env = |key: &str| -> Option<OsString> {
            match key {
                "HOME" => Some(home.as_os_str().to_owned()),
                "XDG_CONFIG_HOME" => Some(xdg_config.as_os_str().to_owned()),
                "XDG_DATA_HOME" => Some(xdg_data.as_os_str().to_owned()),
                "XDG_CACHE_HOME" => Some(xdg_cache.as_os_str().to_owned()),
                "XDG_STATE_HOME" => Some(xdg_state.as_os_str().to_owned()),
                _ => None,
            }
        };
        let paths = resolve_for_family(OsFamily::Linux, &env).expect("resolve linux");
        assert_eq!(paths.config_dir(), xdg_config.join("veyra"));
        assert_eq!(paths.data_dir(), xdg_data.join("veyra"));
        assert_eq!(paths.cache_dir(), xdg_cache.join("veyra"));
        assert_eq!(paths.state_dir(), xdg_state.join("veyra"));
        assert_eq!(paths.logs_dir(), xdg_state.join("veyra").join("logs"));
        assert_eq!(paths.models_dir(), xdg_data.join("veyra").join("models"));

        let fallback_env = |key: &str| -> Option<OsString> {
            match key {
                "HOME" => Some(home.as_os_str().to_owned()),
                "XDG_CONFIG_HOME" => Some(OsString::from("relative-ignored")),
                "XDG_DATA_HOME" => Some(OsString::new()),
                _ => None,
            }
        };
        let fallback =
            resolve_for_family(OsFamily::Linux, &fallback_env).expect("resolve fallback");
        assert_eq!(fallback.config_dir(), home.join(".config/veyra"));
        assert_eq!(fallback.data_dir(), home.join(".local/share/veyra"));
        assert_eq!(fallback.cache_dir(), home.join(".cache/veyra"));
        assert_eq!(fallback.state_dir(), home.join(".local/state/veyra"));
        assert_eq!(fallback.logs_dir(), home.join(".local/state/veyra/logs"));
    }

    #[test]
    fn linux_rejects_missing_or_relative_home() {
        let missing = |_key: &str| -> Option<OsString> { None };
        assert!(matches!(
            resolve_for_family(OsFamily::Linux, &missing),
            Err(PlatformError::Unavailable(_))
        ));

        let relative = |key: &str| -> Option<OsString> {
            (key == "HOME").then(|| OsString::from("relative-home"))
        };
        assert!(matches!(
            resolve_for_family(OsFamily::Linux, &relative),
            Err(PlatformError::Invalid(_))
        ));
    }

    #[test]
    fn windows_conventions_use_appdata_and_localappdata() {
        let dir = tempfile::tempdir().expect("tempdir");
        let base = dir.path();
        let roaming = base.join("AppData").join("Roaming");
        let local = base.join("AppData").join("Local");
        let env = |key: &str| -> Option<OsString> {
            match key {
                "APPDATA" => Some(roaming.as_os_str().to_owned()),
                "LOCALAPPDATA" => Some(local.as_os_str().to_owned()),
                _ => None,
            }
        };
        let paths = resolve_for_family(OsFamily::Windows, &env).expect("resolve windows");
        assert_eq!(paths.config_dir(), roaming.join("Veyra"));
        assert_eq!(paths.data_dir(), local.join("Veyra").join("data"));
        assert_eq!(paths.cache_dir(), local.join("Veyra").join("cache"));
        assert_eq!(paths.state_dir(), local.join("Veyra").join("state"));
        assert_eq!(paths.logs_dir(), local.join("Veyra").join("logs"));
        assert_eq!(
            paths.models_dir(),
            local.join("Veyra").join("data").join("models")
        );

        let missing_local = |key: &str| -> Option<OsString> {
            (key == "APPDATA").then(|| roaming.as_os_str().to_owned())
        };
        assert!(matches!(
            resolve_for_family(OsFamily::Windows, &missing_local),
            Err(PlatformError::Unavailable(_))
        ));

        let relative_roaming = |key: &str| -> Option<OsString> {
            match key {
                "APPDATA" => Some(OsString::from("relative-roaming")),
                "LOCALAPPDATA" => Some(local.as_os_str().to_owned()),
                _ => None,
            }
        };
        assert!(matches!(
            resolve_for_family(OsFamily::Windows, &relative_roaming),
            Err(PlatformError::Invalid(_))
        ));

        let profile = base.join("profile");
        let fallback_env = |key: &str| -> Option<OsString> {
            (key == "USERPROFILE").then(|| profile.as_os_str().to_owned())
        };
        let fallback =
            resolve_for_family(OsFamily::Windows, &fallback_env).expect("resolve fallback");
        assert_eq!(
            fallback.config_dir(),
            profile.join("AppData").join("Roaming").join("Veyra")
        );
        assert_eq!(
            fallback.data_dir(),
            profile
                .join("AppData")
                .join("Local")
                .join("Veyra")
                .join("data")
        );
    }

    #[test]
    fn macos_conventions_use_library_directories() {
        let dir = tempfile::tempdir().expect("tempdir");
        let home = dir.path().join("home");
        let env = |key: &str| -> Option<OsString> {
            (key == "HOME").then(|| home.as_os_str().to_owned())
        };
        let paths = resolve_for_family(OsFamily::MacOs, &env).expect("resolve macos");
        let app_support = home
            .join("Library")
            .join("Application Support")
            .join("Veyra");
        assert_eq!(paths.config_dir(), app_support.join("config"));
        assert_eq!(paths.data_dir(), app_support.join("data"));
        assert_eq!(paths.state_dir(), app_support.join("state"));
        assert_eq!(
            paths.cache_dir(),
            home.join("Library").join("Caches").join("Veyra")
        );
        assert_eq!(
            paths.logs_dir(),
            home.join("Library").join("Logs").join("Veyra")
        );
        assert_eq!(paths.models_dir(), app_support.join("data").join("models"));

        let missing = |_key: &str| -> Option<OsString> { None };
        assert!(matches!(
            resolve_for_family(OsFamily::MacOs, &missing),
            Err(PlatformError::Unavailable(_))
        ));
    }

    #[test]
    fn unsupported_families_fail_explicitly() {
        let empty = |_key: &str| -> Option<OsString> { None };
        for family in [OsFamily::Android, OsFamily::Ios, OsFamily::Other] {
            assert!(matches!(
                resolve_for_family(family, &empty),
                Err(PlatformError::Unsupported(_))
            ));
        }
    }
}
