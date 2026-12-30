//! Shared secret-store contract, fallback lifecycle and resolver integration tests.

use veyra_core::error::PlatformError;
use veyra_core::ports::{SecretBytes, SecretKey, SecretStore, SecretStoreCapability};
use veyra_core::testing::InMemorySecretStore;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use veyra_platform::secret_store::MAX_SECRET_BYTES;
#[cfg(feature = "keychain")]
use veyra_platform::secret_store::OsKeychainSecretStore;
#[cfg(any(
    target_os = "linux",
    target_os = "macos",
    not(all(target_os = "windows", feature = "windows-file-fallback"))
))]
use veyra_platform::secret_store::{FileFallbackSecretStore, SecretPassphrase};
use veyra_platform::secret_store::{
    OS_SECURE_STORAGE_UNAVAILABLE_REASON, select_secret_store_with_probe,
};

#[allow(clippy::expect_used)]
fn run_shared_secret_store_contract(store: &dyn SecretStore) {
    let first_key = SecretKey::parse("host_identity").expect("key");
    let second_key = SecretKey::parse("hf_token").expect("key");
    assert!(store.get(&first_key).expect("missing get").is_none());

    let first = SecretBytes::new(b"first-secret-value".to_vec());
    let second = SecretBytes::new(b"replacement-secret".to_vec());
    store.set(&first_key, &first).expect("set first");
    assert_eq!(
        store
            .get(&first_key)
            .expect("get first")
            .expect("present")
            .expose_secret(),
        b"first-secret-value"
    );
    assert!(store.get(&second_key).expect("other key").is_none());

    store.set(&first_key, &second).expect("replace");
    assert_eq!(
        store
            .get(&first_key)
            .expect("get replacement")
            .expect("present")
            .expose_secret(),
        b"replacement-secret"
    );
    store.delete(&first_key).expect("delete");
    store.delete(&first_key).expect("delete missing idempotent");
    assert!(store.get(&first_key).expect("get after delete").is_none());
}

#[test]
fn in_memory_fake_satisfies_shared_secret_store_contract() {
    let store = InMemorySecretStore::new(SecretStoreCapability::OsKeychain);
    run_shared_secret_store_contract(&store);
    assert_eq!(store.capability(), SecretStoreCapability::OsKeychain);
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn file_fallback_satisfies_shared_contract_and_reopens() {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path().join("secrets");
    let store = FileFallbackSecretStore::create(
        &root,
        SecretPassphrase::new("correct horse battery staple").expect("passphrase"),
    )
    .expect("create fallback");
    assert_eq!(store.capability(), SecretStoreCapability::FileFallback);
    run_shared_secret_store_contract(&store);

    let key = SecretKey::parse("reopen_key").expect("key");
    store
        .set(&key, &SecretBytes::new(b"persisted-secret".to_vec()))
        .expect("set persisted");
    drop(store);
    let reopened = FileFallbackSecretStore::open(
        &root,
        SecretPassphrase::new("correct horse battery staple").expect("passphrase"),
    )
    .expect("reopen");
    assert_eq!(
        reopened
            .get(&key)
            .expect("get")
            .expect("present")
            .expose_secret(),
        b"persisted-secret"
    );
    let oversized = SecretBytes::new(vec![0x11; MAX_SECRET_BYTES + 1]);
    assert!(matches!(
        reopened.set(&key, &oversized),
        Err(PlatformError::Invalid(_))
    ));
    assert!(
        FileFallbackSecretStore::open(
            &root,
            SecretPassphrase::new("wrong passphrase").expect("passphrase")
        )
        .is_err()
    );
}

#[cfg(not(any(
    target_os = "linux",
    target_os = "macos",
    all(target_os = "windows", feature = "windows-file-fallback")
)))]
#[test]
fn file_fallback_fails_closed_on_platforms_without_owner_only_acl_handling() {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path().join("secrets");
    let error = FileFallbackSecretStore::create(
        &root,
        SecretPassphrase::new("correct horse battery staple").expect("passphrase"),
    )
    .expect_err("platform fallback disabled");
    assert!(matches!(error, PlatformError::Unsupported(_)));
    assert!(!root.exists());
}

#[test]
fn resolver_fails_closed_without_os_store_or_explicit_fallback() {
    let store = select_secret_store_with_probe(|| SecretStoreCapability::None, || Ok(None))
        .expect("selector");
    assert_eq!(store.capability(), SecretStoreCapability::None);
    let key = SecretKey::parse("host_identity").expect("key");
    let secret = SecretBytes::new(b"secret".to_vec());
    let error = store.get(&key).expect_err("fail closed");
    assert_eq!(
        error,
        PlatformError::Unsupported(OS_SECURE_STORAGE_UNAVAILABLE_REASON.to_owned())
    );
    assert!(store.set(&key, &secret).is_err());
    assert!(store.delete(&key).is_err());
}

#[test]
fn resolver_uses_explicit_fallback_closure_only_when_os_store_unavailable() {
    let mut called = false;
    let store = select_secret_store_with_probe(
        || SecretStoreCapability::None,
        || {
            called = true;
            Ok(Some(Box::new(InMemorySecretStore::new(
                SecretStoreCapability::FileFallback,
            ))))
        },
    )
    .expect("fallback selection");
    assert!(called);
    assert_eq!(store.capability(), SecretStoreCapability::FileFallback);
    run_shared_secret_store_contract(store.as_ref());
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn resolver_opens_explicit_fallback_after_headless_os_probe() {
    let dir = tempfile::tempdir().expect("tempdir");
    let root = dir.path().join("secrets");
    let initialized = FileFallbackSecretStore::create(
        &root,
        SecretPassphrase::new("correct horse battery staple").expect("passphrase"),
    )
    .expect("create");
    let key = SecretKey::parse("host_identity").expect("key");
    initialized
        .set(&key, &SecretBytes::new(b"fallback-secret".to_vec()))
        .expect("set");
    drop(initialized);

    let store = select_secret_store_with_probe(
        || SecretStoreCapability::None,
        || {
            Ok(Some(Box::new(FileFallbackSecretStore::open(
                &root,
                SecretPassphrase::new("correct horse battery staple").expect("passphrase"),
            )?)))
        },
    )
    .expect("fallback resolver");
    assert_eq!(store.capability(), SecretStoreCapability::FileFallback);
    assert_eq!(
        store
            .get(&key)
            .expect("get")
            .expect("present")
            .expose_secret(),
        b"fallback-secret"
    );
}

#[cfg(feature = "keychain")]
#[test]
#[ignore = "requires an unlocked OS keychain; creates and deletes one isolated test credential"]
fn os_keychain_real_integration_round_trip() {
    assert_eq!(
        veyra_platform::secret_store::probe_os_keychain_capability(),
        SecretStoreCapability::OsKeychain
    );
    let report = veyra_platform::capabilities::PlatformCapabilities::detect();
    assert_eq!(
        report.status_of(veyra_platform::capabilities::PlatformCapability::SecureStorage),
        Some(&veyra_core::capabilities::PlatformCapabilityStatus::Supported)
    );
    let service = format!("com.veyra.host.test.{}", std::process::id());
    let store = OsKeychainSecretStore::with_service(&service).expect("OS keychain store");
    let key = SecretKey::parse("integration_test").expect("key");
    let other_key = SecretKey::parse("integration_test_other").expect("other key");
    let _ = store.delete(&key);
    let _ = store.delete(&other_key);
    store
        .set(
            &key,
            &SecretBytes::new(b"veYra-integration-secret".to_vec()),
        )
        .expect("set");
    assert_eq!(
        store
            .get(&key)
            .expect("get")
            .expect("present")
            .expose_secret(),
        b"veYra-integration-secret"
    );
    assert!(store.get(&other_key).expect("get other").is_none());
    store
        .set(
            &other_key,
            &SecretBytes::new(b"veYra-integration-other".to_vec()),
        )
        .expect("set other");
    assert_eq!(
        store
            .get(&key)
            .expect("get first")
            .expect("present")
            .expose_secret(),
        b"veYra-integration-secret"
    );
    assert_eq!(
        store
            .get(&other_key)
            .expect("get other")
            .expect("present")
            .expose_secret(),
        b"veYra-integration-other"
    );
    store
        .set(
            &key,
            &SecretBytes::new(b"veYra-integration-replacement".to_vec()),
        )
        .expect("replace");
    assert_eq!(
        store
            .get(&key)
            .expect("get")
            .expect("present")
            .expose_secret(),
        b"veYra-integration-replacement"
    );
    assert_eq!(
        store
            .get(&other_key)
            .expect("get other after replace")
            .expect("present")
            .expose_secret(),
        b"veYra-integration-other"
    );
    store.delete(&key).expect("delete");
    assert!(store.get(&key).expect("get deleted").is_none());
    assert_eq!(
        store
            .get(&other_key)
            .expect("get other after delete")
            .expect("present")
            .expose_secret(),
        b"veYra-integration-other"
    );
    store.delete(&other_key).expect("delete other");
    assert!(store.get(&other_key).expect("get deleted other").is_none());
}

#[cfg(target_os = "macos")]
#[allow(unsafe_code)]
mod macos_acl_diagnostics {
    use std::ffi::{CStr, CString, c_char, c_int, c_void};
    use std::os::fd::AsRawFd as _;
    use std::os::unix::ffi::OsStrExt as _;
    use std::os::unix::fs::MetadataExt as _;

    unsafe extern "C" {
        fn __error() -> *mut c_int;
        fn acl_get_fd_np(fd: c_int, acl_type: c_int) -> *mut c_void;
        fn acl_get_file(path: *const c_char, acl_type: c_int) -> *mut c_void;
        fn acl_to_text(acl: *mut c_void, len: *mut isize) -> *mut c_char;
        fn acl_free(acl: *mut c_void) -> c_int;
    }

    const ACL_TYPE_EXTENDED: c_int = 0x0000_0100;

    fn describe_acl(acl: *mut c_void) -> (String, Option<c_int>) {
        if acl.is_null() {
            return ("NULL".to_owned(), None);
        }

        let mut len = 0isize;
        unsafe { *__error() = 0 };
        let text_ptr = unsafe { acl_to_text(acl, &raw mut len) };
        let errno = unsafe { *__error() };
        let representation = if text_ptr.is_null() {
            format!("acl_to_text=NULL(errno={errno})")
        } else {
            let text = unsafe { CStr::from_ptr(text_ptr) }
                .to_string_lossy()
                .into_owned();
            let _ = unsafe { acl_free(text_ptr.cast()) };
            format!("{text} (length={len})")
        };
        let _ = unsafe { acl_free(acl) };
        (representation, Some(errno))
    }

    fn diagnose_path_acl(label: &str, path: &std::path::Path) {
        let c_path = match CString::new(path.as_os_str().as_bytes()) {
            Ok(path) => path,
            Err(error) => {
                eprintln!("ACL DIAGNOSTIC {label}: path contains NUL: {error}");
                return;
            }
        };
        unsafe { *__error() = 0 };
        let acl = unsafe { acl_get_file(c_path.as_ptr(), ACL_TYPE_EXTENDED) };
        let errno = unsafe { *__error() };
        let (result, text_errno) = describe_acl(acl);
        eprintln!(
            "ACL DIAGNOSTIC {label}: acl_get_file result={result}, errno={errno}, acl_to_text_errno={text_errno:?}"
        );
    }

    pub fn diagnose(label: &str, path: &std::path::Path) {
        let metadata = match std::fs::metadata(path) {
            Ok(metadata) => metadata,
            Err(error) => {
                eprintln!(
                    "ACL DIAGNOSTIC {label}: metadata({}) failed: {error}",
                    path.display()
                );
                diagnose_path_acl(label, path);
                return;
            }
        };
        let mut flags =
            rustix::fs::OFlags::RDONLY | rustix::fs::OFlags::NOFOLLOW | rustix::fs::OFlags::CLOEXEC;
        if metadata.is_dir() {
            flags |= rustix::fs::OFlags::DIRECTORY;
        }
        let descriptor = match rustix::fs::open(path, flags, rustix::fs::Mode::empty()) {
            Ok(fd) => std::fs::File::from(fd),
            Err(error) => {
                eprintln!(
                    "ACL DIAGNOSTIC {label}: descriptor open({}) failed: {error}",
                    path.display()
                );
                diagnose_path_acl(label, path);
                return;
            }
        };
        let metadata = match descriptor.metadata() {
            Ok(metadata) => metadata,
            Err(error) => {
                eprintln!("ACL DIAGNOSTIC {label}: fd metadata failed: {error}");
                diagnose_path_acl(label, path);
                return;
            }
        };
        let fd = descriptor.as_raw_fd();
        eprintln!(
            "ACL DIAGNOSTIC {label}: path={}, kind={}, uid={}, mode={:#o}, fd={fd}",
            path.display(),
            if metadata.is_dir() {
                "directory"
            } else if metadata.is_file() {
                "regular file"
            } else {
                "other"
            },
            metadata.uid(),
            metadata.mode() & 0o7777
        );

        unsafe { *__error() = 0 };
        let acl = unsafe { acl_get_fd_np(fd, ACL_TYPE_EXTENDED) };
        let errno = unsafe { *__error() };
        let (result, text_errno) = describe_acl(acl);
        eprintln!(
            "ACL DIAGNOSTIC {label}: acl_get_fd_np result={result}, errno={errno}, acl_to_text_errno={text_errno:?}"
        );
        diagnose_path_acl(label, path);
    }
}

#[cfg(target_os = "macos")]
struct MacOsAclCleanup(Vec<(std::path::PathBuf, &'static str)>);

#[cfg(target_os = "macos")]
impl MacOsAclCleanup {
    fn track(&mut self, path: &std::path::Path, entry: &'static str) {
        self.0.push((path.to_owned(), entry));
    }

    fn cleanup(&mut self) -> Result<(), String> {
        use std::process::Command;

        while let Some((path, entry)) = self.0.pop() {
            let output = match Command::new("/bin/chmod")
                .args(["-a", entry])
                .arg(&path)
                .output()
            {
                Ok(output) => output,
                Err(error) => {
                    self.0.push((path, entry));
                    return Err(format!("could not run chmod -a: {error}"));
                }
            };
            eprintln!(
                "ACL DIAGNOSTIC cleanup chmod -a {entry:?} {}: status={}, stderr={}",
                path.display(),
                output.status,
                String::from_utf8_lossy(&output.stderr)
            );
            if !output.status.success() {
                self.0.push((path, entry));
                return Err(format!("chmod -a failed with {}", output.status));
            }
        }
        Ok(())
    }
}

#[cfg(target_os = "macos")]
impl Drop for MacOsAclCleanup {
    fn drop(&mut self) {
        use std::process::Command;

        for (path, entry) in self.0.drain(..) {
            match Command::new("/bin/chmod")
                .args(["-a", entry])
                .arg(&path)
                .output()
            {
                Ok(output) if output.status.success() => {}
                Ok(output) => eprintln!(
                    "ACL DIAGNOSTIC cleanup failed for {}: status={}, stderr={}",
                    path.display(),
                    output.status,
                    String::from_utf8_lossy(&output.stderr)
                ),
                Err(error) => eprintln!(
                    "ACL DIAGNOSTIC cleanup could not run for {}: {error}",
                    path.display()
                ),
            }
        }
    }
}

#[cfg(target_os = "macos")]
#[test]
fn macos_extended_acl_is_rejected_on_root_and_key_files() {
    use std::process::Command;

    let dir = tempfile::tempdir().expect("tempdir");
    let mut acl_cleanup = MacOsAclCleanup(Vec::new());
    let root = dir.path().join("secrets");
    let store = FileFallbackSecretStore::create(
        &root,
        SecretPassphrase::new("correct horse battery staple").expect("passphrase"),
    )
    .expect("create fallback");
    let key = SecretKey::parse("host_identity").expect("key");
    store
        .set(&key, &SecretBytes::new(b"acl-secret".to_vec()))
        .expect("set");
    let key_file = std::fs::read_dir(&root)
        .expect("read root")
        .map(|entry| entry.expect("entry").path())
        .find(|path| {
            path.extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| extension.eq_ignore_ascii_case("vkey"))
        })
        .expect("key file");
    let key_acl = "everyone deny delete";
    let output = Command::new("/bin/chmod")
        .args(["+a", key_acl, key_file.to_str().expect("utf8 key path")])
        .output()
        .expect("chmod +a key");
    acl_cleanup.track(&key_file, key_acl);
    eprintln!(
        "ACL DIAGNOSTIC chmod +a {key_acl:?} {}: status={}, stdout={}, stderr={}",
        key_file.display(),
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.status.success());
    assert!(matches!(store.get(&key), Err(PlatformError::Invalid(_))));
    assert!(matches!(
        store.set(&key, &SecretBytes::new(b"replacement".to_vec())),
        Err(PlatformError::Invalid(_))
    ));
    assert!(matches!(store.delete(&key), Err(PlatformError::Invalid(_))));

    let metadata_file = root.join("store.meta");
    let acl_root = dir.path().join("secrets-root-acl");
    let _root_store = FileFallbackSecretStore::create(
        &acl_root,
        SecretPassphrase::new("correct horse battery staple").expect("passphrase"),
    )
    .expect("create root");
    let root_acl = "everyone deny list";
    let output = Command::new("/bin/chmod")
        .args(["+a", root_acl])
        .arg(&acl_root)
        .output()
        .expect("chmod +a root");
    acl_cleanup.track(&acl_root, root_acl);
    eprintln!(
        "ACL DIAGNOSTIC chmod +a {root_acl:?} {}: status={}, stdout={}, stderr={}",
        acl_root.display(),
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.status.success());

    let ls_output = Command::new("/bin/ls")
        .args(["-lde"])
        .arg(&acl_root)
        .output()
        .expect("ls -lde root");
    eprintln!(
        "ACL DIAGNOSTIC /bin/ls -lde {}: status={}, stdout={}, stderr={}",
        acl_root.display(),
        ls_output.status,
        String::from_utf8_lossy(&ls_output.stdout),
        String::from_utf8_lossy(&ls_output.stderr)
    );

    macos_acl_diagnostics::diagnose("normal directory", &root);
    macos_acl_diagnostics::diagnose("ACL-protected root directory", &acl_root);
    macos_acl_diagnostics::diagnose("normal regular file", &metadata_file);
    macos_acl_diagnostics::diagnose("ACL-protected key file", &key_file);

    assert!(matches!(
        FileFallbackSecretStore::open(
            &acl_root,
            SecretPassphrase::new("correct horse battery staple").expect("passphrase")
        ),
        Err(PlatformError::Invalid(_))
    ));
    let cleanup_result = acl_cleanup.cleanup();
    assert!(
        cleanup_result.is_ok(),
        "failed to clean up test ACL entries: {cleanup_result:?}"
    );
}
