//! Pure Windows path validation for the D-15 file fallback.
//!
//! Kept free of Win32 calls so the path rules are unit-tested on Linux CI as
//! well as compiled into the Windows feature build.

use veyra_core::error::PlatformError;

const UNSAFE_PATH_REASON: &str = "secret store path is unsafe";
/// Maximum root path length in UTF-16 code units.
///
/// Win32 `MAX_PATH` allows 259 code units before the terminating NUL. The
/// longest fixed store file name (`key-<64 hex>.vkey`, 73 code units) plus the
/// separator therefore caps the accepted root at 185 code units so every
/// derived path fits without requiring long-path support.
const MAX_ROOT_PATH_UNITS: usize = 185;
/// Maximum NTFS path component length in UTF-16 code units.
const MAX_COMPONENT_UNITS: usize = 255;

fn invalid_path() -> PlatformError {
    PlatformError::Invalid(UNSAFE_PATH_REASON.to_owned())
}

/// Validates a Windows root path as UTF-16 code units.
///
/// Accepts only an absolute local drive path (`X:\...` or `X:/...`) with at
/// least one normal component, at most 185 UTF-16 code units (leaving room for
/// the fixed store file names within Win32 `MAX_PATH` minus the terminating
/// NUL) and components of at most 255 UTF-16 code units. Rejects
/// UNC/verbatim/device/root-relative and drive-relative forms, `..`/`.`
/// components, empty components, trailing separators, alternate data streams,
/// illegal characters, trailing dots or spaces, overlong paths or components,
/// and reserved device names.
pub(super) fn validate_root_wide(wide: &[u16]) -> Result<(), PlatformError> {
    if wide.len() < 4 || wide.len() > MAX_ROOT_PATH_UNITS || wide.contains(&0) {
        return Err(invalid_path());
    }
    let drive = wide[0];
    let is_ascii_letter = (u16::from(b'A')..=u16::from(b'Z')).contains(&drive)
        || (u16::from(b'a')..=u16::from(b'z')).contains(&drive);
    if !is_ascii_letter || wide[1] != u16::from(b':') {
        return Err(invalid_path());
    }
    let first_separator = wide[2];
    if first_separator != u16::from(b'\\') && first_separator != u16::from(b'/') {
        return Err(invalid_path());
    }
    let rest = &wide[3..];
    if rest.is_empty() {
        return Err(invalid_path());
    }
    if let Some(&last) = rest.last()
        && (last == u16::from(b'\\') || last == u16::from(b'/'))
    {
        return Err(invalid_path());
    }

    let mut start = 0_usize;
    for (index, &unit) in rest.iter().enumerate() {
        if unit == u16::from(b'\\') || unit == u16::from(b'/') {
            if index == start {
                return Err(invalid_path());
            }
            validate_component_wide(&rest[start..index])?;
            start = index + 1;
        }
    }
    if start >= rest.len() {
        return Err(invalid_path());
    }
    validate_component_wide(&rest[start..])?;
    Ok(())
}

/// Validates one Windows path component as UTF-16 code units.
pub(super) fn validate_component_wide(component: &[u16]) -> Result<(), PlatformError> {
    if component.is_empty() || component.len() > MAX_COMPONENT_UNITS || component.contains(&0) {
        return Err(invalid_path());
    }
    for &unit in component {
        if unit < 0x20
            || matches!(
                unit,
                0x22 | 0x2a | 0x2f | 0x3a | 0x3c | 0x3e | 0x3f | 0x5c | 0x7c
            )
        {
            return Err(invalid_path());
        }
    }
    let Some(&last) = component.last() else {
        return Err(invalid_path());
    };
    if last == u16::from(b'.') || last == u16::from(b' ') {
        return Err(invalid_path());
    }
    if component == [u16::from(b'.')] || component == [u16::from(b'.'), u16::from(b'.')] {
        return Err(invalid_path());
    }
    let lowered = String::from_utf16_lossy(component).to_ascii_lowercase();
    let base = lowered
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end_matches([' ', '.']);
    let reserved = matches!(base, "con" | "prn" | "aux" | "nul" | "conin$" | "conout$") || {
        let mut chars = base.chars();
        matches!(
            (
                chars.next(),
                chars.next(),
                chars.next(),
                chars.next(),
                chars.next()
            ),
            (Some('c'), Some('o'), Some('m'), Some(suffix), None)
                | (Some('l'), Some('p'), Some('t'), Some(suffix), None)
                if suffix.is_ascii_digit() || matches!(suffix, '¹' | '²' | '³')
        )
    };
    if reserved {
        return Err(invalid_path());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{validate_component_wide, validate_root_wide};

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().collect()
    }

    #[test]
    fn accepts_local_absolute_drive_paths() {
        for path in [
            r"C:\Users\test\AppData\Local\Veyra\state\secrets",
            "C:/Users/test/AppData/Local/Veyra/state/secrets",
            r"D:\a",
            r"c:\Veyra\secrets",
        ] {
            assert!(validate_root_wide(&wide(path)).is_ok(), "path: {path}");
        }
    }

    #[test]
    fn rejects_non_local_relative_and_ambiguous_forms() {
        for path in [
            "",
            r"secrets",
            r"foo\bar",
            r"\secrets",
            "/secrets",
            r"C:secrets",
            r"C:\",
            r"C:\secrets\",
            r"C:\secrets\\nested",
            r"C:\secrets\..\other",
            r"C:\secrets\.\other",
            r"\\server\share\secrets",
            r"\\?\C:\secrets",
            r"\\.\C:\secrets",
            r"\\?\UNC\server\share\secrets",
            r"C:\secrets:stream",
            r"C:\secrets\foo:bar",
            r"C:\secrets\bad<name",
            r"C:\secrets\bad|name",
            r"C:\secrets\bad?name",
            r"C:\secrets\bad*name",
            r"C:\secrets\trailing.",
            r"C:\secrets\trailing ",
            r"C:\secrets\CON",
            r"C:\secrets\con.txt",
            r"C:\secrets\COM1",
            r"C:\secrets\LPT9",
            "C:\\secrets\\COM¹",
            "C:\\secrets\\com¹.txt",
            "C:\\secrets\\COM²",
            "C:\\secrets\\COM³",
            "C:\\secrets\\LPT¹",
            "C:\\secrets\\LPT²",
            "C:\\secrets\\lpt³.txt",
            r"C:\secrets\NUL",
            r"C:\secrets\CONIN$",
            r"C:\secrets\CONOUT$",
            r"C:\secrets\CON .txt",
            "C:\\secrets\\control\u{0001}",
        ] {
            assert!(
                validate_root_wide(&wide(path)).is_err(),
                "path should be rejected: {path:?}"
            );
        }
    }

    #[test]
    fn component_validation_rejects_illegal_names() {
        for name in [
            "",
            ".",
            "..",
            "a.",
            "a ",
            "a:b",
            "a/b",
            "a\\b",
            "a<b",
            "a>b",
            "a\"b",
            "a|b",
            "a?b",
            "a*b",
            "CON",
            "PRN",
            "AUX",
            "NUL",
            "COM0",
            "COM1",
            "LPT0",
            "LPT9",
            "COM¹",
            "COM²",
            "COM³",
            "LPT¹",
            "LPT²",
            "LPT³",
            "com¹.txt",
            "lpt³.log",
            "CONIN$",
            "CONOUT$",
        ] {
            assert!(
                validate_component_wide(&wide(name)).is_err(),
                "component should be rejected: {name:?}"
            );
        }
        for name in [
            "secrets",
            "key-0123.vkey",
            ".tmp-abcd",
            "Veyra state",
            "数据",
        ] {
            assert!(
                validate_component_wide(&wide(name)).is_ok(),
                "component should be accepted: {name:?}"
            );
        }
    }

    #[test]
    fn enforces_path_and_component_length_bounds() {
        let max_component = "a".repeat(255);
        let too_long_component = "a".repeat(256);
        assert!(validate_component_wide(&wide(&max_component)).is_ok());
        assert!(validate_component_wide(&wide(&too_long_component)).is_err());

        // 3 ("C:\") + 182 = 185 UTF-16 units is the maximum accepted root.
        let max_root = format!("C:\\{}", "a".repeat(182));
        assert_eq!(max_root.encode_utf16().count(), 185);
        assert!(validate_root_wide(&wide(&max_root)).is_ok());

        let too_long_root = format!("C:\\{}", "a".repeat(183));
        assert_eq!(too_long_root.encode_utf16().count(), 186);
        assert!(validate_root_wide(&wide(&too_long_root)).is_err());

        // The longest fixed store file name plus separator must fit within 259
        // UTF-16 units (Win32 MAX_PATH minus NUL) from the maximum root.
        let key_name = format!("key-{}.vkey", "0".repeat(64));
        let temp_name = format!(".tmp-{}", "0".repeat(32));
        assert_eq!(key_name.encode_utf16().count(), 73);
        assert_eq!(temp_name.encode_utf16().count(), 37);
        assert!(validate_component_wide(&wide(&key_name)).is_ok());
        assert_eq!(
            max_root.encode_utf16().count() + 1 + key_name.encode_utf16().count(),
            259
        );
        assert_eq!(
            max_root.encode_utf16().count() + 1 + temp_name.encode_utf16().count(),
            223
        );

        // A root within the old 259-unit limit is still rejected; a 256-unit
        // component is rejected directly by component validation.
        let old_limit_root = format!("C:\\{}\\b", "a".repeat(254));
        assert_eq!(old_limit_root.encode_utf16().count(), 259);
        assert!(validate_root_wide(&wide(&old_limit_root)).is_err());
        let overlong_component_root = format!("C:\\{too_long_component}");
        assert!(validate_root_wide(&wide(&overlong_component_root)).is_err());
    }
}
