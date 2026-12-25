//! Operating-system identity detection without `unsafe` or external commands.
//!
//! Detection is intentionally conservative: unavailable facts stay `None` rather than
//! being guessed. On Linux, bounded reads of `/etc/os-release` and
//! `/proc/sys/kernel/osrelease` provide version and kernel information when present.
//! Windows and macOS report only the detected family and architecture; their version and
//! kernel fields stay `None` until sanitized native probes exist. Virtualization is not
//! detected in this milestone and is always `None`.

use std::fs::File;
use std::io::Read;
use std::path::Path;

use serde::{Deserialize, Serialize};
use veyra_core::selection::OsInfo as CoreOsInfo;

const OS_RELEASE_PATH: &str = "/etc/os-release";
const KERNEL_RELEASE_PATH: &str = "/proc/sys/kernel/osrelease";
const MAX_OS_RELEASE_BYTES: usize = 64 * 1024;
const MAX_KERNEL_RELEASE_BYTES: usize = 1024;

/// Operating-system family detected at compile time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OsFamily {
    /// Linux.
    Linux,
    /// Microsoft Windows.
    Windows,
    /// Apple macOS.
    #[serde(rename = "macos")]
    MacOs,
    /// Android.
    Android,
    /// Apple iOS/iPadOS.
    Ios,
    /// Any other or unknown OS family.
    Other,
}

impl OsFamily {
    /// Returns the compile-time target OS family.
    #[must_use]
    pub fn current() -> Self {
        match std::env::consts::OS {
            "linux" => Self::Linux,
            "windows" => Self::Windows,
            "macos" => Self::MacOs,
            "android" => Self::Android,
            "ios" => Self::Ios,
            _ => Self::Other,
        }
    }

    /// Returns the canonical lowercase family name used by the core `OsInfo` type.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Linux => "linux",
            Self::Windows => "windows",
            Self::MacOs => "macos",
            Self::Android => "android",
            Self::Ios => "ios",
            Self::Other => "other",
        }
    }
}

/// Operating-system information detected without `unsafe` or external commands.
///
/// On Linux, `version` is read from a bounded `/etc/os-release` (`PRETTY_NAME` preferred,
/// then `VERSION_ID`, then `VERSION`) and `kernel` from a bounded
/// `/proc/sys/kernel/osrelease`. On Windows and macOS only `family` and `arch` are
/// reported; `version` and `kernel` remain `None`. `virtualization` is always `None`
/// because no honest detection is implemented in this milestone.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformOsInfo {
    /// Detected operating-system family.
    pub family: OsFamily,
    /// Target CPU architecture (`std::env::consts::ARCH`).
    pub arch: String,
    /// Human-readable OS version when reliably available.
    pub version: Option<String>,
    /// Kernel release when reliably available.
    pub kernel: Option<String>,
    /// Virtualization hint when honestly detectable (currently always `None`).
    pub virtualization: Option<String>,
}

impl PlatformOsInfo {
    /// Detects OS information for the current host.
    #[must_use]
    pub fn detect() -> Self {
        let family = detect_os_family();
        let (version, kernel) = match family {
            OsFamily::Linux => (read_linux_os_version(), read_linux_kernel_version()),
            _ => (None, None),
        };
        Self {
            family,
            arch: std::env::consts::ARCH.to_owned(),
            version,
            kernel,
            virtualization: None,
        }
    }

    /// Converts this report into the core hardware-profile `OsInfo` type.
    #[must_use]
    pub fn to_core_os_info(&self) -> CoreOsInfo {
        CoreOsInfo {
            family: self.family.as_str().to_owned(),
            version: self.version.clone(),
            kernel: self.kernel.clone(),
            arch: self.arch.clone(),
            virtualization: self.virtualization.clone(),
        }
    }
}

/// Detects the compile-time target OS family.
#[must_use]
pub fn detect_os_family() -> OsFamily {
    OsFamily::current()
}

/// Detects operating-system information for the current host.
#[must_use]
pub fn detect_os_info() -> PlatformOsInfo {
    PlatformOsInfo::detect()
}

fn read_linux_os_version() -> Option<String> {
    let contents = read_bounded_utf8(Path::new(OS_RELEASE_PATH), MAX_OS_RELEASE_BYTES)?;
    parse_os_release_version(&contents)
}

fn read_linux_kernel_version() -> Option<String> {
    let contents = read_bounded_utf8(Path::new(KERNEL_RELEASE_PATH), MAX_KERNEL_RELEASE_BYTES)?;
    let trimmed = contents.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

fn read_bounded_utf8(path: &Path, max_bytes: usize) -> Option<String> {
    let file = File::open(path).ok()?;
    let take_limit = u64::try_from(max_bytes).unwrap_or(u64::MAX);
    let mut limited = file.take(take_limit.saturating_add(1));
    let mut bytes = Vec::new();
    limited.read_to_end(&mut bytes).ok()?;
    if bytes.len() > max_bytes {
        return None;
    }
    String::from_utf8(bytes).ok()
}

fn parse_os_release_version(contents: &str) -> Option<String> {
    let mut pretty_name = None;
    let mut version_id = None;
    let mut version = None;
    for line in contents.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, raw_value)) = line.split_once('=') else {
            continue;
        };
        let value = unquote_os_release_value(raw_value.trim());
        if value.is_empty() {
            continue;
        }
        match key.trim() {
            "PRETTY_NAME" => pretty_name = Some(value),
            "VERSION_ID" => version_id = Some(value),
            "VERSION" => version = Some(value),
            _ => {}
        }
    }
    pretty_name.or(version_id).or(version)
}

fn unquote_os_release_value(raw: &str) -> String {
    for quote in ['"', '\''] {
        if let Some(inner) = raw
            .strip_prefix(quote)
            .and_then(|rest| rest.strip_suffix(quote))
        {
            return inner.to_owned();
        }
    }
    raw.to_owned()
}

#[cfg(test)]
mod tests {
    use super::{PlatformOsInfo, detect_os_info, parse_os_release_version, read_bounded_utf8};

    #[test]
    fn detects_current_os_honestly() {
        let info = detect_os_info();
        assert!(!info.family.as_str().is_empty());
        assert_eq!(info.arch, std::env::consts::ARCH);
        assert!(!info.arch.is_empty());
        assert!(info.virtualization.is_none());

        let core = info.to_core_os_info();
        assert_eq!(core.family, info.family.as_str());
        assert_eq!(core.arch, info.arch);
        assert_eq!(core.version, info.version);
        assert_eq!(core.kernel, info.kernel);
        assert_eq!(core.virtualization, info.virtualization);

        if !cfg!(target_os = "linux") {
            assert!(info.version.is_none());
            assert!(info.kernel.is_none());
        }
    }

    #[test]
    fn os_release_parsing_prefers_honest_fields() {
        let contents = concat!(
            "NAME=\"Example Linux\"\n",
            "# comment\n",
            "VERSION_ID=\"24.04\"\n",
            "VERSION=\"24.04 LTS\"\n",
            "PRETTY_NAME=\"Example Linux 24.04 LTS\"\n"
        );
        assert_eq!(
            parse_os_release_version(contents).as_deref(),
            Some("Example Linux 24.04 LTS")
        );
        assert_eq!(
            parse_os_release_version("VERSION_ID='42'\n").as_deref(),
            Some("42")
        );
        assert_eq!(
            parse_os_release_version("VERSION=\"9.1\"\nPRETTY_NAME=\"\"\n").as_deref(),
            Some("9.1")
        );
        assert_eq!(parse_os_release_version("NAME=OnlyName\n"), None);
        assert_eq!(parse_os_release_version(""), None);
    }

    #[test]
    fn bounded_read_rejects_oversized_files() {
        let dir = tempfile::tempdir().expect("tempdir");
        let small = dir.path().join("small");
        std::fs::write(&small, b"12345678").expect("write small");
        assert_eq!(read_bounded_utf8(&small, 8).as_deref(), Some("12345678"));

        let large = dir.path().join("large");
        std::fs::write(&large, b"123456789").expect("write large");
        assert_eq!(read_bounded_utf8(&large, 8), None);

        let missing = dir.path().join("missing");
        assert_eq!(read_bounded_utf8(&missing, 8), None);
    }

    #[test]
    fn platform_os_info_serializes_core_compatible_family() {
        let info = PlatformOsInfo {
            family: super::OsFamily::Linux,
            arch: "x86_64".to_owned(),
            version: None,
            kernel: None,
            virtualization: None,
        };
        let value = serde_json::to_value(&info).expect("serialize");
        assert_eq!(value["family"], "linux");
        assert_eq!(value["arch"], "x86_64");
        assert!(value["version"].is_null());
    }
}
