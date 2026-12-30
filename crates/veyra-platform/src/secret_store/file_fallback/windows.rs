//! Windows filesystem/ACL backend for the D-15 passphrase-wrapped fallback.
//!
//! This module is compiled only on Windows when the non-default
//! `windows-file-fallback` feature is enabled. The default Windows build keeps
//! the fallback fail-closed (`Unsupported`) until native Windows 11 runtime
//! verification of this implementation is completed.
//!
//! Security controls:
//! - Root paths must be absolute local disk paths; UNC/verbatim/device prefixes,
//!   `..`/`.` components, colons/alternate data streams, NULs, trailing dots or
//!   spaces and reserved device names are rejected. The root is bounded so every
//!   fixed store file name fits within `MAX_PATH`, and its parent directory must
//!   already exist (missing ancestors are not created).
//! - Existing ancestors, the root directory, and every target file are checked
//!   for reparse points; file opens use `FILE_FLAG_OPEN_REPARSE_POINT`.
//! - New directories and files are created atomically with a protected,
//!   owner-only DACL (current user SID only) through `SECURITY_ATTRIBUTES`.
//! - Every opened/created handle is verified to be owned by the current user
//!   with `SE_DACL_PRESENT | SE_DACL_PROTECTED`, a non-null valid DACL, and only
//!   `ACCESS_ALLOWED` ACEs for the current user SID (no inherited or foreign
//!   ACEs). Any verification or lookup failure fails closed.
//! - Metadata is published without clobbering via handle-based
//!   `SetFileInformationByHandle(FileRenameInfo)` with `ReplaceIfExists = false`;
//!   per-key updates use same-directory temp files and replace after validating
//!   the existing target. Deletion uses handle-based `FILE_DISPOSITION_INFO`.
//!
//! All Win32 FFI calls are confined to this audited module and each call has a
//! `// SAFETY:` comment. Callers must still supply owner-controlled ancestors;
//! the store checks the final root and reparse-point properties but does not
//! audit ancestor DACLs. Same-user malware, administrators taking ownership,
//! and rollback of valid ciphertext remain documented residual risks.

#![allow(unsafe_code)]

use std::ffi::c_void;
use std::fs::File;
use std::io::{Read as _, Write as _};
use std::os::windows::ffi::OsStrExt as _;
use std::os::windows::fs::MetadataExt as _;
use std::os::windows::io::{AsRawHandle as _, FromRawHandle as _, OwnedHandle, RawHandle};
use std::path::Path;
use std::ptr;

use veyra_core::error::PlatformError;
use veyra_core::ports::{SecretBytes, SecretKey};
use windows_sys::Win32::Foundation::{
    ERROR_ALREADY_EXISTS, ERROR_FILE_EXISTS, ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND,
    GENERIC_READ, GENERIC_WRITE, GetLastError, HANDLE, INVALID_HANDLE_VALUE, LocalFree,
};
use windows_sys::Win32::Security::Authorization::{
    ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW, GetSecurityInfo,
    SDDL_REVISION_1, SE_FILE_OBJECT,
};
use windows_sys::Win32::Security::{
    ACCESS_ALLOWED_ACE, ACE_HEADER, ACL, ACL_SIZE_INFORMATION, AclSizeInformation,
    DACL_SECURITY_INFORMATION, EqualSid, GetAce, GetAclInformation, GetLengthSid,
    GetSecurityDescriptorControl, GetSecurityDescriptorOwner, GetTokenInformation, INHERITED_ACE,
    IsValidAcl, IsValidSecurityDescriptor, OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID,
    SE_DACL_PRESENT, SE_DACL_PROTECTED, SECURITY_ATTRIBUTES, SECURITY_MAX_SID_SIZE, TOKEN_QUERY,
    TOKEN_USER, TokenUser,
};
use windows_sys::Win32::Storage::FileSystem::{
    CREATE_NEW, CreateDirectoryW, CreateFileW, DELETE, FILE_ATTRIBUTE_NORMAL,
    FILE_ATTRIBUTE_REPARSE_POINT, FILE_DISPOSITION_INFO, FILE_FLAG_BACKUP_SEMANTICS,
    FILE_FLAG_OPEN_REPARSE_POINT, FILE_READ_ATTRIBUTES, FILE_RENAME_INFO, FILE_SHARE_DELETE,
    FILE_SHARE_NONE, FILE_SHARE_READ, FILE_SHARE_WRITE, FileDispositionInfo, FileRenameInfo,
    GetDriveTypeW, GetVolumeInformationW, OPEN_EXISTING, READ_CONTROL, SetFileInformationByHandle,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use zeroize::Zeroizing;

use super::{
    ENTRY_EXISTS_REASON, FILE_READ_FAILED_REASON, FILE_WRITE_FAILED_REASON,
    FileFallbackSecretStore, MASTER_KEY_LEN, MAX_FILE_LEN, META_FILE_LEN, META_FILE_NAME,
    NOT_EMPTY_REASON, NOT_INITIALIZED_REASON, ReadFailure, STORE_ID_LEN, UNSAFE_PATH_REASON,
    auth_error, fill_random, hex_encode, random_array, secret_file_name, unwrap_metadata,
    unwrap_secret, wrap_metadata, wrap_secret,
};
use crate::secret_store::{MAX_SECRET_BYTES, SecretPassphrase};

// From WinNT.h: ACCESS_ALLOWED_ACE_TYPE is 0; kept local to avoid enabling the
// broad SystemServices feature of windows-sys.
const ACCESS_ALLOWED_ACE_TYPE: u8 = 0;
const MAX_TOKEN_INFO_BYTES: u32 = 65_536;
const MAX_SID_STRING_UNITS: usize = 256;
const DRIVE_FIXED: u32 = 3;

struct CurrentUser {
    sid: [u8; SECURITY_MAX_SID_SIZE as usize],
    sid_len: u32,
}

impl CurrentUser {
    fn current() -> Result<Self, PlatformError> {
        let mut token: HANDLE = ptr::null_mut();
        // SAFETY: GetCurrentProcess returns a valid pseudo-handle. OpenProcessToken
        // writes a valid handle on success; we check the BOOL result and null.
        if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &raw mut token) } == 0
            || token.is_null()
        {
            return Err(PlatformError::Io(FILE_READ_FAILED_REASON.to_owned()));
        }
        // SAFETY: token is a valid handle returned by OpenProcessToken and is
        // owned by this OwnedHandle, which closes it on drop.
        let token = unsafe { OwnedHandle::from_raw_handle(token as RawHandle) };

        let mut needed = 0_u32;
        // SAFETY: querying the required buffer size with a null buffer is
        // documented to fail with ERROR_INSUFFICIENT_BUFFER and set `needed`.
        unsafe {
            GetTokenInformation(
                token.as_raw_handle() as HANDLE,
                TokenUser,
                ptr::null_mut(),
                0,
                &raw mut needed,
            );
        }
        if needed == 0 || needed > MAX_TOKEN_INFO_BYTES {
            return Err(PlatformError::Io(FILE_READ_FAILED_REASON.to_owned()));
        }

        // Use u64 elements so the buffer is suitably aligned for TOKEN_USER.
        let mut buffer = vec![0_u64; (needed as usize).div_ceil(8)];
        // SAFETY: buffer is aligned and at least `needed` bytes; the API writes
        // a TOKEN_USER structure into it on success.
        if unsafe {
            GetTokenInformation(
                token.as_raw_handle() as HANDLE,
                TokenUser,
                buffer.as_mut_ptr().cast::<c_void>(),
                needed,
                &raw mut needed,
            )
        } == 0
        {
            return Err(PlatformError::Io(FILE_READ_FAILED_REASON.to_owned()));
        }

        // SAFETY: the successful call above wrote a TOKEN_USER at the start of
        // the aligned buffer; User.Sid points inside the same buffer.
        let sid_ptr = unsafe { (*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid };
        if sid_ptr.is_null() {
            return Err(PlatformError::Io(FILE_READ_FAILED_REASON.to_owned()));
        }
        // SAFETY: sid_ptr is a valid SID inside the live token buffer.
        let sid_len = unsafe { GetLengthSid(sid_ptr) };
        if sid_len == 0 || sid_len as usize > SECURITY_MAX_SID_SIZE as usize {
            return Err(PlatformError::Io(FILE_READ_FAILED_REASON.to_owned()));
        }
        let mut sid = [0_u8; SECURITY_MAX_SID_SIZE as usize];
        // SAFETY: sid_len bytes at sid_ptr are valid and fit in `sid`.
        unsafe {
            ptr::copy_nonoverlapping(sid_ptr.cast::<u8>(), sid.as_mut_ptr(), sid_len as usize);
        }
        Ok(Self { sid, sid_len })
    }

    fn sid_ptr(&self) -> PSID {
        self.sid.as_ptr().cast_mut().cast::<c_void>()
    }

    fn sid_string(&self) -> Result<String, PlatformError> {
        let mut wide = ptr::null_mut();
        // SAFETY: sid_ptr is a valid SID; on success the API allocates a
        // null-terminated UTF-16 string in `wide` that is freed below.
        if unsafe { ConvertSidToStringSidW(self.sid_ptr(), &raw mut wide) } == 0 || wide.is_null() {
            return Err(PlatformError::Io(FILE_READ_FAILED_REASON.to_owned()));
        }
        let mut len = 0_usize;
        // SAFETY: `wide` is a null-terminated allocated string; the loop is
        // bounded by MAX_SID_STRING_UNITS and stops at the terminator.
        while len < MAX_SID_STRING_UNITS {
            // SAFETY: reading index `len` is within the allocated string until
            // the NUL terminator is found.
            if unsafe { *wide.add(len) } == 0 {
                break;
            }
            len += 1;
        }
        let result = if len == MAX_SID_STRING_UNITS {
            Err(PlatformError::Io(FILE_READ_FAILED_REASON.to_owned()))
        } else {
            // SAFETY: `len` code units before the NUL terminator are valid.
            let slice = unsafe { std::slice::from_raw_parts(wide, len) };
            String::from_utf16(slice)
                .map_err(|_| PlatformError::Io(FILE_READ_FAILED_REASON.to_owned()))
        };
        // SAFETY: `wide` was allocated by ConvertSidToStringSidW and is freed
        // exactly once; the return value is ignored.
        unsafe {
            LocalFree(wide.cast());
        }
        result
    }
}

struct OwnedSecurityDescriptor(PSECURITY_DESCRIPTOR);

impl OwnedSecurityDescriptor {
    fn owner_only(user: &CurrentUser, directory: bool) -> Result<Self, PlatformError> {
        let sid = user.sid_string()?;
        let inheritance = if directory { "OICI;" } else { "" };
        let sddl = format!("O:{sid}D:P(A;{inheritance}FA;;;{sid})");
        let wide = wide_from_str(&sddl)?;
        let mut descriptor: PSECURITY_DESCRIPTOR = ptr::null_mut();
        // SAFETY: `wide` is null-terminated; the API allocates the security
        // descriptor on success, which is owned by Self and freed on drop.
        if unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                wide.as_ptr(),
                SDDL_REVISION_1,
                &raw mut descriptor,
                ptr::null_mut(),
            )
        } == 0
            || descriptor.is_null()
        {
            return Err(PlatformError::Io(FILE_WRITE_FAILED_REASON.to_owned()));
        }
        Ok(Self(descriptor))
    }

    fn attributes(&self) -> SECURITY_ATTRIBUTES {
        SECURITY_ATTRIBUTES {
            nLength: u32::try_from(std::mem::size_of::<SECURITY_ATTRIBUTES>()).unwrap_or(u32::MAX),
            lpSecurityDescriptor: self.0,
            bInheritHandle: 0,
        }
    }
}

impl Drop for OwnedSecurityDescriptor {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: the descriptor was allocated by
            // ConvertStringSecurityDescriptorToSecurityDescriptorW and is freed
            // exactly once.
            unsafe {
                LocalFree(self.0.cast());
            }
        }
    }
}

struct OwnedSecurityInfo(PSECURITY_DESCRIPTOR);

impl Drop for OwnedSecurityInfo {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: GetSecurityInfo allocates this descriptor with LocalAlloc;
            // it is freed exactly once.
            unsafe {
                LocalFree(self.0.cast());
            }
        }
    }
}

fn wide_from_str(value: &str) -> Result<Vec<u16>, PlatformError> {
    let mut wide: Vec<u16> = value.encode_utf16().collect();
    if wide.contains(&0) {
        return Err(PlatformError::Invalid(UNSAFE_PATH_REASON.to_owned()));
    }
    wide.push(0);
    Ok(wide)
}

fn path_to_wide(path: &Path) -> Result<Vec<u16>, PlatformError> {
    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    if wide.is_empty() || wide.contains(&0) {
        return Err(PlatformError::Invalid(UNSAFE_PATH_REASON.to_owned()));
    }
    wide.push(0);
    Ok(wide)
}

fn file_from_handle(handle: HANDLE) -> Result<File, PlatformError> {
    if handle.is_null() || handle == INVALID_HANDLE_VALUE {
        return Err(PlatformError::Io(FILE_READ_FAILED_REASON.to_owned()));
    }
    // SAFETY: `handle` is a valid handle returned by CreateFileW and ownership
    // is transferred exactly once to OwnedHandle/File, which closes it on drop.
    let owned = unsafe { OwnedHandle::from_raw_handle(handle as RawHandle) };
    Ok(File::from(owned))
}

fn validate_root_path(root: &Path) -> Result<(), PlatformError> {
    if !root.is_absolute() || root.file_name().is_none() {
        return Err(PlatformError::Invalid(
            "secret store root must be an absolute directory path".to_owned(),
        ));
    }
    let wide: Vec<u16> = root.as_os_str().encode_wide().collect();
    super::windows_path::validate_root_wide(&wide)?;
    validate_local_ntfs_volume(wide[0])
}

fn validate_local_ntfs_volume(drive: u16) -> Result<(), PlatformError> {
    let root = [drive, u16::from(b':'), u16::from(b'\\'), 0];
    // SAFETY: `root` is a null-terminated drive root path; GetDriveTypeW returns
    // a documented drive-type code.
    let drive_type = unsafe { GetDriveTypeW(root.as_ptr()) };
    if drive_type != DRIVE_FIXED {
        return Err(PlatformError::Invalid(UNSAFE_PATH_REASON.to_owned()));
    }
    let mut filesystem = [0_u16; 16];
    let fs_len = u32::try_from(filesystem.len()).unwrap_or(u32::MAX);
    // SAFETY: `root` is null-terminated; `filesystem` is a valid writable buffer
    // of `fs_len` UTF-16 code units; null optional out pointers are permitted.
    let ok = unsafe {
        GetVolumeInformationW(
            root.as_ptr(),
            ptr::null_mut(),
            0,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            filesystem.as_mut_ptr(),
            fs_len,
        )
    };
    if ok == 0 {
        return Err(PlatformError::Invalid(UNSAFE_PATH_REASON.to_owned()));
    }
    let name_len = filesystem
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(filesystem.len());
    let name = String::from_utf16_lossy(&filesystem[..name_len]);
    if !name.eq_ignore_ascii_case("NTFS") {
        return Err(PlatformError::Invalid(UNSAFE_PATH_REASON.to_owned()));
    }
    Ok(())
}

fn validate_ancestors(root: &Path) -> Result<(), PlatformError> {
    for ancestor in root.ancestors().skip(1) {
        if ancestor.as_os_str().is_empty() {
            continue;
        }
        let wide = path_to_wide(ancestor)?;
        // SAFETY: `wide` is null-terminated; returns a valid handle or
        // INVALID_HANDLE_VALUE. OPEN_REPARSE_POINT prevents following the final
        // component so a reparse point can be detected from handle metadata.
        let handle = unsafe {
            CreateFileW(
                wide.as_ptr(),
                FILE_READ_ATTRIBUTES | READ_CONTROL,
                FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                ptr::null(),
                OPEN_EXISTING,
                FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
                ptr::null_mut(),
            )
        };
        if handle == INVALID_HANDLE_VALUE || handle.is_null() {
            // SAFETY: GetLastError reads the calling thread's last error code.
            let error = unsafe { GetLastError() };
            if error == ERROR_FILE_NOT_FOUND || error == ERROR_PATH_NOT_FOUND {
                continue;
            }
            return Err(PlatformError::Io(FILE_READ_FAILED_REASON.to_owned()));
        }
        let file = file_from_handle(handle)?;
        let metadata = file
            .metadata()
            .map_err(|_| PlatformError::Io(FILE_READ_FAILED_REASON.to_owned()))?;
        if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 || !metadata.is_dir() {
            return Err(PlatformError::Invalid(UNSAFE_PATH_REASON.to_owned()));
        }
    }
    Ok(())
}

fn require_parent_dir(root: &Path) -> Result<(), PlatformError> {
    let Some(parent) = root.parent() else {
        return Err(PlatformError::Invalid(UNSAFE_PATH_REASON.to_owned()));
    };
    let wide = path_to_wide(parent)?;
    // SAFETY: `wide` is null-terminated; returns a valid handle or
    // INVALID_HANDLE_VALUE.
    let handle = unsafe {
        CreateFileW(
            wide.as_ptr(),
            FILE_READ_ATTRIBUTES | READ_CONTROL,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
            ptr::null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE || handle.is_null() {
        // SAFETY: GetLastError reads the calling thread's last error code.
        let error = unsafe { GetLastError() };
        return match error {
            ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => Err(PlatformError::Invalid(
                "secret store parent directory must exist".to_owned(),
            )),
            _ => Err(PlatformError::Io(FILE_READ_FAILED_REASON.to_owned())),
        };
    }
    let file = file_from_handle(handle)?;
    let metadata = file
        .metadata()
        .map_err(|_| PlatformError::Io(FILE_READ_FAILED_REASON.to_owned()))?;
    if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 || !metadata.is_dir() {
        return Err(PlatformError::Invalid(UNSAFE_PATH_REASON.to_owned()));
    }
    Ok(())
}

fn verify_owner_only_dacl(file: &File, user: &CurrentUser) -> Result<(), ReadFailure> {
    let mut owner: PSID = ptr::null_mut();
    let mut dacl: *mut ACL = ptr::null_mut();
    let mut descriptor: PSECURITY_DESCRIPTOR = ptr::null_mut();
    // SAFETY: the handle is a valid open file/directory handle; GetSecurityInfo
    // writes owner/dacl pointers into the allocated descriptor on success.
    let error = unsafe {
        GetSecurityInfo(
            file.as_raw_handle() as HANDLE,
            SE_FILE_OBJECT,
            OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION,
            &raw mut owner,
            ptr::null_mut(),
            &raw mut dacl,
            ptr::null_mut(),
            &raw mut descriptor,
        )
    };
    if error != 0 || descriptor.is_null() {
        return Err(ReadFailure::UnsafePermissions);
    }
    let _guard = OwnedSecurityInfo(descriptor);
    // SAFETY: descriptor is a valid pointer returned by GetSecurityInfo.
    if unsafe { IsValidSecurityDescriptor(descriptor) } == 0 {
        return Err(ReadFailure::UnsafePermissions);
    }
    // SAFETY: owner is a valid SID pointer inside descriptor; user.sid_ptr() is
    // a valid copied SID.
    if owner.is_null() || unsafe { EqualSid(owner, user.sid_ptr()) } == 0 {
        return Err(ReadFailure::UnsafePermissions);
    }
    let mut descriptor_owner: PSID = ptr::null_mut();
    let mut owner_defaulted = 0_i32;
    // SAFETY: descriptor is valid; GetSecurityDescriptorOwner writes the owner
    // SID pointer into `descriptor_owner` on success.
    if unsafe {
        GetSecurityDescriptorOwner(
            descriptor,
            &raw mut descriptor_owner,
            &raw mut owner_defaulted,
        )
    } == 0
        || descriptor_owner.is_null()
        || unsafe { EqualSid(descriptor_owner, user.sid_ptr()) } == 0
    {
        return Err(ReadFailure::UnsafePermissions);
    }

    let mut control = 0_u16;
    let mut revision = 0_u32;
    // SAFETY: descriptor is valid and live; control/revision are valid out
    // pointers.
    if unsafe { GetSecurityDescriptorControl(descriptor, &raw mut control, &raw mut revision) } == 0
    {
        return Err(ReadFailure::UnsafePermissions);
    }
    if control & SE_DACL_PRESENT == 0 || control & SE_DACL_PROTECTED == 0 {
        return Err(ReadFailure::UnsafePermissions);
    }
    // SAFETY: dacl is either null or a valid ACL pointer inside descriptor.
    if dacl.is_null() || unsafe { IsValidAcl(dacl) } == 0 {
        return Err(ReadFailure::UnsafePermissions);
    }

    let mut size_info = ACL_SIZE_INFORMATION::default();
    let size_info_len =
        u32::try_from(std::mem::size_of::<ACL_SIZE_INFORMATION>()).unwrap_or(u32::MAX);
    // SAFETY: dacl is a valid ACL; size_info is correctly sized and aligned.
    if unsafe {
        GetAclInformation(
            dacl.cast(),
            (&raw mut size_info).cast::<c_void>(),
            size_info_len,
            AclSizeInformation,
        )
    } == 0
    {
        return Err(ReadFailure::UnsafePermissions);
    }
    let acl_len =
        usize::try_from(size_info.AclBytesInUse).map_err(|_| ReadFailure::UnsafePermissions)?;
    verify_dacl_entries(dacl, size_info.AceCount, acl_len, user)
}

fn verify_dacl_entries(
    dacl: *mut ACL,
    ace_count: u32,
    acl_len: usize,
    user: &CurrentUser,
) -> Result<(), ReadFailure> {
    if ace_count == 0 || acl_len < std::mem::size_of::<ACL>() || ace_count as usize > acl_len / 4 {
        return Err(ReadFailure::UnsafePermissions);
    }
    let user_sid_len = user.sid_len as usize;
    let inherited_ace = u8::try_from(INHERITED_ACE).unwrap_or(u8::MAX);
    let acl_base = dacl.cast::<u8>();
    let header_len = std::mem::size_of::<ACE_HEADER>();
    for index in 0..ace_count {
        let mut ace_ptr: *mut c_void = ptr::null_mut();
        // SAFETY: dacl is valid and index < AceCount; GetAce writes an ACE
        // pointer inside dacl on success.
        if unsafe { GetAce(dacl, index, &raw mut ace_ptr) } == 0 || ace_ptr.is_null() {
            return Err(ReadFailure::UnsafePermissions);
        }
        let ace_offset = (ace_ptr as usize)
            .checked_sub(acl_base as usize)
            .ok_or(ReadFailure::UnsafePermissions)?;
        if ace_offset
            .checked_add(header_len)
            .is_none_or(|end| end > acl_len)
        {
            return Err(ReadFailure::UnsafePermissions);
        }
        // SAFETY: ace_offset + size_of::<ACE_HEADER>() is within the ACL.
        let header = unsafe { &*(ace_ptr.cast::<ACE_HEADER>()) };
        let ace_size = usize::from(header.AceSize);
        if header.AceType != ACCESS_ALLOWED_ACE_TYPE
            || header.AceFlags & inherited_ace != 0
            || ace_size < 8 + user_sid_len
            || ace_offset
                .checked_add(ace_size)
                .is_none_or(|end| end > acl_len)
        {
            return Err(ReadFailure::UnsafePermissions);
        }
        // SAFETY: the ACE is an ACCESS_ALLOWED_ACE with a size within the ACL
        // and large enough for header+mask+current-user SID; SidStart is the
        // SID start.
        let ace = unsafe { &*(ace_ptr.cast::<ACCESS_ALLOWED_ACE>()) };
        let sid_ptr = ptr::addr_of!(ace.SidStart).cast::<c_void>().cast_mut();
        // SAFETY: sid_ptr points to the SID inside the validated ACE; the
        // length check below confirms it fits within the remaining ACE bytes
        // before it is compared with the copied current-user SID.
        let sid_len = unsafe { GetLengthSid(sid_ptr) };
        let sid_bytes = usize::try_from(sid_len).map_err(|_| ReadFailure::UnsafePermissions)?;
        if sid_len != user.sid_len || sid_bytes < 8 || sid_bytes > ace_size.saturating_sub(8) {
            return Err(ReadFailure::UnsafePermissions);
        }
        // SAFETY: sid_ptr points to a SID whose length is validated to fit in
        // the ACE and match the current-user SID length; user.sid_ptr() is a
        // valid copied SID.
        if unsafe { EqualSid(sid_ptr, user.sid_ptr()) } == 0 {
            return Err(ReadFailure::UnsafePermissions);
        }
    }
    Ok(())
}

fn validate_root_file(file: &File, user: &CurrentUser) -> Result<(), ReadFailure> {
    let metadata = file.metadata().map_err(|_| ReadFailure::Io)?;
    if !metadata.is_dir() || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(ReadFailure::UnsafePath);
    }
    verify_owner_only_dacl(file, user)
}

fn validate_regular_file(file: &File, user: &CurrentUser) -> Result<(), ReadFailure> {
    let metadata = file.metadata().map_err(|_| ReadFailure::Io)?;
    if !metadata.is_file() || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
        return Err(ReadFailure::UnsafePath);
    }
    verify_owner_only_dacl(file, user)
}

fn open_existing_root(root: &Path, user: &CurrentUser) -> Result<File, PlatformError> {
    validate_ancestors(root)?;
    let wide = path_to_wide(root)?;
    // SAFETY: `wide` is null-terminated; the call returns a valid handle or
    // INVALID_HANDLE_VALUE. OPEN_REPARSE_POINT avoids following reparse points.
    let handle = unsafe {
        CreateFileW(
            wide.as_ptr(),
            GENERIC_READ | READ_CONTROL,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
            ptr::null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE || handle.is_null() {
        // SAFETY: GetLastError reads the calling thread's last error code.
        let error = unsafe { GetLastError() };
        return match error {
            ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => Err(PlatformError::Unavailable(
                NOT_INITIALIZED_REASON.to_owned(),
            )),
            _ => Err(PlatformError::Io(FILE_READ_FAILED_REASON.to_owned())),
        };
    }
    let file = file_from_handle(handle)?;
    validate_root_file(&file, user).map_err(ReadFailure::into_platform)?;
    Ok(file)
}

fn open_or_create_root(root: &Path, user: &CurrentUser) -> Result<File, PlatformError> {
    match open_existing_root(root, user) {
        Ok(file) => return Ok(file),
        Err(PlatformError::Unavailable(_)) => {}
        Err(error) => return Err(error),
    }
    validate_ancestors(root)?;
    require_parent_dir(root)?;
    let descriptor = OwnedSecurityDescriptor::owner_only(user, true)?;
    let attributes = descriptor.attributes();
    let wide = path_to_wide(root)?;
    // SAFETY: `wide` is null-terminated and `attributes` references a live
    // security descriptor for the duration of the call.
    let created = unsafe { CreateDirectoryW(wide.as_ptr(), &raw const attributes) };
    if created == 0 {
        // SAFETY: GetLastError reads the calling thread's last error code.
        let error = unsafe { GetLastError() };
        if error != ERROR_ALREADY_EXISTS {
            return Err(PlatformError::Io(FILE_WRITE_FAILED_REASON.to_owned()));
        }
    }
    open_existing_root(root, user)
}

fn directory_is_empty(root: &Path) -> Result<bool, PlatformError> {
    let mut entries = std::fs::read_dir(root)
        .map_err(|_| PlatformError::Io(FILE_READ_FAILED_REASON.to_owned()))?;
    match entries.next() {
        None => Ok(true),
        Some(Ok(_)) => Ok(false),
        Some(Err(_)) => Err(PlatformError::Io(FILE_READ_FAILED_REASON.to_owned())),
    }
}

fn read_file_at(
    root: &Path,
    name: &str,
    max_len: usize,
    user: &CurrentUser,
) -> Result<Vec<u8>, ReadFailure> {
    let path = root.join(name);
    let wide = path_to_wide(&path).map_err(|_| ReadFailure::UnsafePath)?;
    // SAFETY: `wide` is null-terminated; the call returns a valid handle or
    // INVALID_HANDLE_VALUE. OPEN_REPARSE_POINT + BACKUP_SEMANTICS lets us
    // inspect reparse points/directories without following them.
    let handle = unsafe {
        CreateFileW(
            wide.as_ptr(),
            GENERIC_READ | READ_CONTROL,
            FILE_SHARE_READ,
            ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
            ptr::null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE || handle.is_null() {
        // SAFETY: GetLastError reads the calling thread's last error code.
        let error = unsafe { GetLastError() };
        return match error {
            ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => Err(ReadFailure::NotFound),
            _ => Err(ReadFailure::Io),
        };
    }
    let file = file_from_handle(handle).map_err(|_| ReadFailure::Io)?;
    validate_regular_file(&file, user)?;
    let metadata = file.metadata().map_err(|_| ReadFailure::Io)?;
    let length = usize::try_from(metadata.len()).map_err(|_| ReadFailure::Invalid)?;
    if length > max_len {
        return Err(ReadFailure::Invalid);
    }
    let mut bytes = Vec::with_capacity(length);
    let limit = u64::try_from(max_len)
        .map_err(|_| ReadFailure::Io)?
        .saturating_add(1);
    let mut limited = file.take(limit);
    limited
        .read_to_end(&mut bytes)
        .map_err(|_| ReadFailure::Io)?;
    if bytes.len() != length || bytes.len() > max_len {
        return Err(ReadFailure::Invalid);
    }
    Ok(bytes)
}

fn create_temp_file(root: &Path, user: &CurrentUser) -> Result<(String, File), PlatformError> {
    let descriptor = OwnedSecurityDescriptor::owner_only(user, false)?;
    let attributes = descriptor.attributes();
    for _ in 0..4 {
        let random = random_array::<16>()?;
        let temp_name = format!(".tmp-{}", hex_encode(&random));
        let path = root.join(&temp_name);
        let wide = path_to_wide(&path)?;
        // SAFETY: `wide` is null-terminated; `attributes` references a live
        // owner-only descriptor; CREATE_NEW + share-none prevents clobbering.
        let handle = unsafe {
            CreateFileW(
                wide.as_ptr(),
                GENERIC_WRITE | FILE_READ_ATTRIBUTES | READ_CONTROL | DELETE,
                FILE_SHARE_NONE,
                &raw const attributes,
                CREATE_NEW,
                FILE_ATTRIBUTE_NORMAL | FILE_FLAG_OPEN_REPARSE_POINT,
                ptr::null_mut(),
            )
        };
        if handle == INVALID_HANDLE_VALUE || handle.is_null() {
            // SAFETY: GetLastError reads the calling thread's last error code.
            let error = unsafe { GetLastError() };
            if error == ERROR_FILE_EXISTS || error == ERROR_ALREADY_EXISTS {
                continue;
            }
            return Err(PlatformError::Io(FILE_WRITE_FAILED_REASON.to_owned()));
        }
        let file = file_from_handle(handle)?;
        if let Err(failure) = validate_regular_file(&file, user) {
            let _ = mark_handle_for_delete(&file);
            drop(file);
            return Err(failure.into_platform());
        }
        return Ok((temp_name, file));
    }
    Err(PlatformError::Io(FILE_WRITE_FAILED_REASON.to_owned()))
}

fn mark_handle_for_delete(file: &File) -> Result<(), PlatformError> {
    let info = FILE_DISPOSITION_INFO { DeleteFile: true };
    let info_len = u32::try_from(std::mem::size_of::<FILE_DISPOSITION_INFO>()).unwrap_or(u32::MAX);
    // SAFETY: the handle is valid with DELETE access; `info` is a correctly
    // sized FILE_DISPOSITION_INFO.
    if unsafe {
        SetFileInformationByHandle(
            file.as_raw_handle() as HANDLE,
            FileDispositionInfo,
            (&raw const info).cast::<c_void>(),
            info_len,
        )
    } == 0
    {
        return Err(PlatformError::Io(FILE_WRITE_FAILED_REASON.to_owned()));
    }
    Ok(())
}

fn write_temp_file(root: &Path, bytes: &[u8], user: &CurrentUser) -> Result<File, PlatformError> {
    let (_, mut file) = create_temp_file(root, user)?;
    let write_result = file.write_all(bytes).and_then(|()| file.sync_all());
    if write_result.is_err() {
        let _ = mark_handle_for_delete(&file);
        drop(file);
        return Err(PlatformError::Io(FILE_WRITE_FAILED_REASON.to_owned()));
    }
    if let Err(failure) = validate_regular_file(&file, user) {
        let _ = mark_handle_for_delete(&file);
        drop(file);
        return Err(failure.into_platform());
    }
    Ok(file)
}

fn rename_file_by_handle(file: &File, target: &Path, replace: bool) -> Result<(), PlatformError> {
    let wide_target = path_to_wide(target)?;
    let file_name_units = wide_target.len().saturating_sub(1);
    let name_bytes = file_name_units
        .checked_mul(std::mem::size_of::<u16>())
        .ok_or_else(|| PlatformError::Io(FILE_WRITE_FAILED_REASON.to_owned()))?;
    let header_size = std::mem::offset_of!(FILE_RENAME_INFO, FileName);
    let total_size = header_size
        .checked_add(name_bytes)
        .ok_or_else(|| PlatformError::Io(FILE_WRITE_FAILED_REASON.to_owned()))?;
    let total_size_u32 = u32::try_from(total_size)
        .map_err(|_| PlatformError::Io(FILE_WRITE_FAILED_REASON.to_owned()))?;
    let name_len_u32 = u32::try_from(name_bytes)
        .map_err(|_| PlatformError::Io(FILE_WRITE_FAILED_REASON.to_owned()))?;
    let mut buffer = vec![0_u64; total_size.div_ceil(8)];
    let base = buffer.as_mut_ptr().cast::<u8>();
    // SAFETY: `base` is aligned and the buffer is at least `total_size` bytes;
    // all writes use offsets derived from FILE_RENAME_INFO's layout and stay
    // within the allocation. The handle remains open across the rename.
    unsafe {
        base.add(std::mem::offset_of!(FILE_RENAME_INFO, Anonymous))
            .write(u8::from(replace));
        base.add(std::mem::offset_of!(FILE_RENAME_INFO, RootDirectory))
            .cast::<HANDLE>()
            .write_unaligned(ptr::null_mut());
        base.add(std::mem::offset_of!(FILE_RENAME_INFO, FileNameLength))
            .cast::<u32>()
            .write_unaligned(name_len_u32);
        ptr::copy_nonoverlapping(
            wide_target.as_ptr().cast::<u8>(),
            base.add(header_size),
            name_bytes,
        );
    }
    // SAFETY: `buffer` is valid and `total_size_u32` bytes; the handle is valid
    // and was opened with DELETE access; FileName is the full target path.
    if unsafe {
        SetFileInformationByHandle(
            file.as_raw_handle() as HANDLE,
            FileRenameInfo,
            base.cast::<c_void>(),
            total_size_u32,
        )
    } == 0
    {
        // SAFETY: GetLastError reads the calling thread's last error code.
        let error = unsafe { GetLastError() };
        if !replace && (error == ERROR_ALREADY_EXISTS || error == ERROR_FILE_EXISTS) {
            return Err(PlatformError::Invalid(ENTRY_EXISTS_REASON.to_owned()));
        }
        return Err(PlatformError::Io(FILE_WRITE_FAILED_REASON.to_owned()));
    }
    Ok(())
}

fn validate_existing_target(target: &Path, user: &CurrentUser) -> Result<(), PlatformError> {
    let wide = path_to_wide(target)?;
    // SAFETY: `wide` is null-terminated; returns a handle or INVALID_HANDLE_VALUE.
    let handle = unsafe {
        CreateFileW(
            wide.as_ptr(),
            FILE_READ_ATTRIBUTES | READ_CONTROL,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
            ptr::null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE || handle.is_null() {
        // SAFETY: GetLastError reads the calling thread's last error code.
        let error = unsafe { GetLastError() };
        return match error {
            ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => Ok(()),
            _ => Err(PlatformError::Io(FILE_WRITE_FAILED_REASON.to_owned())),
        };
    }
    let file = file_from_handle(handle)?;
    validate_regular_file(&file, user).map_err(ReadFailure::into_platform)
}

fn write_atomic(
    root: &Path,
    target: &str,
    bytes: &[u8],
    user: &CurrentUser,
) -> Result<(), PlatformError> {
    let target_path = root.join(target);
    validate_existing_target(&target_path, user)?;
    let file = write_temp_file(root, bytes, user)?;
    if let Err(error) = rename_file_by_handle(&file, &target_path, true) {
        let _ = mark_handle_for_delete(&file);
        drop(file);
        return Err(error);
    }
    // The same handle was validated before publication, and handle-based rename
    // preserves the file object. Do not report a post-publication validation
    // error after the target is already live.
    drop(file);
    Ok(())
}

fn write_new_atomic(
    root: &Path,
    target: &str,
    bytes: &[u8],
    user: &CurrentUser,
) -> Result<(), PlatformError> {
    let target_path = root.join(target);
    let file = write_temp_file(root, bytes, user)?;
    if let Err(error) = rename_file_by_handle(&file, &target_path, false) {
        let _ = mark_handle_for_delete(&file);
        drop(file);
        return Err(error);
    }
    // See `write_atomic`: validation happened before handle-based publication.
    drop(file);
    Ok(())
}

impl FileFallbackSecretStore {
    /// Explicitly initializes a new fallback store in an empty owner-only
    /// directory (Windows feature-gated implementation).
    ///
    /// The root must be a local fixed NTFS path within the accepted length
    /// bound, and its parent directory must already exist; missing ancestors
    /// are not created. The root directory itself is created if absent.
    ///
    /// # Errors
    ///
    /// Returns [`PlatformError::Invalid`] for an invalid/non-absolute path,
    /// unsafe permissions/ACL/reparse state or non-empty directory, or an
    /// I/O/cryptographic error when initialization fails.
    pub fn create(
        root: impl AsRef<Path>,
        passphrase: SecretPassphrase,
    ) -> Result<Self, PlatformError> {
        let root = root.as_ref();
        validate_root_path(root)?;
        let user = CurrentUser::current()?;
        let root_dir = open_or_create_root(root, &user)?;
        if !directory_is_empty(root)? {
            return Err(PlatformError::Invalid(NOT_EMPTY_REASON.to_owned()));
        }
        let store_id = random_array::<STORE_ID_LEN>()?;
        let mut master_key = Zeroizing::new([0_u8; MASTER_KEY_LEN]);
        fill_random(master_key.as_mut_slice())?;
        let metadata = wrap_metadata(&passphrase, &store_id, &master_key)?;
        drop(passphrase);
        write_new_atomic(root, META_FILE_NAME, &metadata, &user)?;
        Ok(Self {
            root_dir,
            root_path: root.to_path_buf(),
            store_id,
            master_key,
        })
    }

    /// Unlocks an existing fallback store with its passphrase (Windows
    /// feature-gated implementation).
    ///
    /// # Errors
    ///
    /// Returns [`PlatformError::Unavailable`] when the store is not initialized,
    /// [`PlatformError::Invalid`] for unsafe paths/permissions/ACL/reparse
    /// state, or the uniform authentication/format error when the passphrase or
    /// metadata is invalid.
    pub fn open(
        root: impl AsRef<Path>,
        passphrase: SecretPassphrase,
    ) -> Result<Self, PlatformError> {
        let root = root.as_ref();
        validate_root_path(root)?;
        let user = CurrentUser::current()?;
        let root_dir = open_existing_root(root, &user)?;
        let metadata = match read_file_at(root, META_FILE_NAME, META_FILE_LEN, &user) {
            Ok(bytes) => bytes,
            Err(ReadFailure::NotFound) => {
                if directory_is_empty(root)? {
                    return Err(PlatformError::Unavailable(
                        NOT_INITIALIZED_REASON.to_owned(),
                    ));
                }
                return Err(auth_error());
            }
            Err(failure) => return Err(failure.into_platform()),
        };
        let (store_id, master_key) = unwrap_metadata(&metadata, &passphrase)?;
        drop(passphrase);
        Ok(Self {
            root_dir,
            root_path: root.to_path_buf(),
            store_id,
            master_key,
        })
    }

    pub(super) fn verify_root(&self) -> Result<(), PlatformError> {
        let user = CurrentUser::current()?;
        validate_ancestors(&self.root_path)?;
        validate_root_file(&self.root_dir, &user).map_err(ReadFailure::into_platform)
    }

    pub(super) fn get_inner(&self, key: &SecretKey) -> Result<Option<SecretBytes>, PlatformError> {
        self.verify_root()?;
        let user = CurrentUser::current()?;
        let file_name = secret_file_name(key);
        let bytes = match read_file_at(&self.root_path, &file_name, MAX_FILE_LEN, &user) {
            Ok(bytes) => bytes,
            Err(ReadFailure::NotFound) => return Ok(None),
            Err(failure) => return Err(failure.into_platform()),
        };
        unwrap_secret(&self.store_id, &self.master_key, key, &bytes).map(Some)
    }

    pub(super) fn set_inner(
        &self,
        key: &SecretKey,
        value: &SecretBytes,
    ) -> Result<(), PlatformError> {
        self.verify_root()?;
        let user = CurrentUser::current()?;
        if value.expose_secret().len() > MAX_SECRET_BYTES {
            return Err(PlatformError::Invalid(format!(
                "secret exceeds maximum supported length of {MAX_SECRET_BYTES} bytes"
            )));
        }
        let file_name = secret_file_name(key);
        match read_file_at(&self.root_path, &file_name, MAX_FILE_LEN, &user) {
            Ok(existing) => {
                let _ = unwrap_secret(&self.store_id, &self.master_key, key, &existing)?;
            }
            Err(ReadFailure::NotFound) => {}
            Err(failure) => return Err(failure.into_platform()),
        }
        let wrapped = wrap_secret(&self.store_id, &self.master_key, key, value.expose_secret())?;
        write_atomic(&self.root_path, &file_name, &wrapped, &user)
    }

    pub(super) fn delete_inner(&self, key: &SecretKey) -> Result<(), PlatformError> {
        self.verify_root()?;
        let user = CurrentUser::current()?;
        let file_name = secret_file_name(key);
        let path = self.root_path.join(&file_name);
        let wide = path_to_wide(&path)
            .map_err(|_| PlatformError::Invalid(UNSAFE_PATH_REASON.to_owned()))?;
        // SAFETY: `wide` is null-terminated; returns a handle or INVALID_HANDLE_VALUE.
        let handle = unsafe {
            CreateFileW(
                wide.as_ptr(),
                DELETE | FILE_READ_ATTRIBUTES | READ_CONTROL,
                FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                ptr::null(),
                OPEN_EXISTING,
                FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
                ptr::null_mut(),
            )
        };
        if handle == INVALID_HANDLE_VALUE || handle.is_null() {
            // SAFETY: GetLastError reads the calling thread's last error code.
            let error = unsafe { GetLastError() };
            if error == ERROR_FILE_NOT_FOUND || error == ERROR_PATH_NOT_FOUND {
                return Ok(());
            }
            return Err(PlatformError::Io(FILE_WRITE_FAILED_REASON.to_owned()));
        }
        let file = file_from_handle(handle)?;
        validate_regular_file(&file, &user).map_err(ReadFailure::into_platform)?;
        mark_handle_for_delete(&file)?;
        drop(file);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use tempfile::tempdir;
    use veyra_core::error::PlatformError;
    use veyra_core::ports::{SecretBytes, SecretKey, SecretStore, SecretStoreCapability};

    use super::{FileFallbackSecretStore, META_FILE_NAME, SecretPassphrase};

    #[allow(clippy::expect_used)]
    fn passphrase(value: &str) -> SecretPassphrase {
        SecretPassphrase::new(value).expect("passphrase")
    }

    #[allow(clippy::expect_used)]
    fn root_entries(root: &std::path::Path) -> Vec<String> {
        std::fs::read_dir(root)
            .expect("read root")
            .map(|entry| {
                entry
                    .expect("entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect()
    }

    #[allow(clippy::expect_used)]
    fn run_command(program: &str, args: &[&str]) {
        let status = Command::new(program)
            .args(args)
            .status()
            .expect("spawn command");
        assert!(status.success(), "command failed: {program} {args:?}");
    }

    #[test]
    fn windows_fallback_roundtrip_reopen_replace_delete_and_no_plaintext() {
        let dir = tempdir().expect("tempdir");
        let root = dir.path().join("secrets");
        let store =
            FileFallbackSecretStore::create(&root, passphrase("correct horse battery staple"))
                .expect("create fallback");
        assert_eq!(store.capability(), SecretStoreCapability::FileFallback);
        let key = SecretKey::parse("host_identity").expect("key");
        assert!(store.get(&key).expect("missing").is_none());
        store
            .set(&key, &SecretBytes::new(b"FIRST_SECRET_CANARY".to_vec()))
            .expect("set first");
        assert_eq!(
            store
                .get(&key)
                .expect("get first")
                .expect("present")
                .expose_secret(),
            b"FIRST_SECRET_CANARY"
        );
        store
            .set(&key, &SecretBytes::new(b"SECOND_SECRET_CANARY".to_vec()))
            .expect("replace");
        assert_eq!(
            store
                .get(&key)
                .expect("get second")
                .expect("present")
                .expose_secret(),
            b"SECOND_SECRET_CANARY"
        );
        let entries = root_entries(&root);
        assert!(entries.contains(&META_FILE_NAME.to_owned()));
        let mut all_bytes = Vec::new();
        for entry in &entries {
            all_bytes.extend(std::fs::read(root.join(entry)).expect("read store file"));
        }
        assert!(
            !all_bytes
                .windows(b"FIRST_SECRET_CANARY".len())
                .any(|window| window == b"FIRST_SECRET_CANARY")
        );
        assert!(
            !all_bytes
                .windows(b"SECOND_SECRET_CANARY".len())
                .any(|window| window == b"SECOND_SECRET_CANARY")
        );
        drop(store);

        let reopened =
            FileFallbackSecretStore::open(&root, passphrase("correct horse battery staple"))
                .expect("reopen");
        assert_eq!(
            reopened
                .get(&key)
                .expect("get reopened")
                .expect("present")
                .expose_secret(),
            b"SECOND_SECRET_CANARY"
        );
        assert!(FileFallbackSecretStore::open(&root, passphrase("wrong passphrase")).is_err());
        reopened.delete(&key).expect("delete");
        reopened.delete(&key).expect("delete missing idempotent");
        assert!(reopened.get(&key).expect("get deleted").is_none());
        assert_eq!(root_entries(&root), vec![META_FILE_NAME.to_owned()]);
    }

    #[test]
    fn windows_rejects_invalid_paths_without_creating_root() {
        let dir = tempdir().expect("tempdir");
        for relative in [
            "relative-secrets",
            r"\root-relative",
            r"\\server\share\secrets",
            r"\\?\C:\secrets",
            r"\\.\C:\secrets",
        ] {
            let error = FileFallbackSecretStore::create(
                relative,
                passphrase("correct horse battery staple"),
            )
            .expect_err("invalid path must fail");
            assert!(
                matches!(error, PlatformError::Invalid(_)),
                "path: {relative}"
            );
        }
        let bad = dir.path().join("bad:stream");
        assert!(matches!(
            FileFallbackSecretStore::create(&bad, passphrase("correct horse battery staple")),
            Err(PlatformError::Invalid(_))
        ));
        assert!(!bad.exists());
    }

    #[test]
    fn windows_requires_existing_parent_and_rejects_directory_as_key() {
        let dir = tempdir().expect("tempdir");
        let missing_parent = dir.path().join("missing").join("secrets");
        assert!(matches!(
            FileFallbackSecretStore::create(
                &missing_parent,
                passphrase("correct horse battery staple")
            ),
            Err(PlatformError::Invalid(_))
        ));
        assert!(!missing_parent.exists());

        let root = dir.path().join("secrets");
        let store =
            FileFallbackSecretStore::create(&root, passphrase("correct horse battery staple"))
                .expect("create");
        let key = SecretKey::parse("host_identity").expect("key");
        let key_path = root.join(super::secret_file_name(&key));
        std::fs::create_dir(&key_path).expect("directory as key");
        assert!(matches!(store.get(&key), Err(PlatformError::Invalid(_))));
        assert!(matches!(
            store.set(&key, &SecretBytes::new(b"x".to_vec())),
            Err(PlatformError::Invalid(_))
        ));
        assert!(matches!(store.delete(&key), Err(PlatformError::Invalid(_))));
    }

    #[test]
    fn windows_rejects_extra_acl_on_root_and_key_file() {
        let dir = tempdir().expect("tempdir");
        let root = dir.path().join("secrets");
        let store =
            FileFallbackSecretStore::create(&root, passphrase("correct horse battery staple"))
                .expect("create");
        let key = SecretKey::parse("host_identity").expect("key");
        store
            .set(&key, &SecretBytes::new(b"secret".to_vec()))
            .expect("set");

        let root_str = root.to_str().expect("utf8 root");
        run_command("icacls", &[root_str, "/grant", "*S-1-1-0:(R)"]);
        assert!(matches!(
            FileFallbackSecretStore::open(&root, passphrase("correct horse battery staple")),
            Err(PlatformError::Invalid(_))
        ));

        let key_root = dir.path().join("secrets-key-acl");
        let key_store =
            FileFallbackSecretStore::create(&key_root, passphrase("correct horse battery staple"))
                .expect("create key store");
        key_store
            .set(&key, &SecretBytes::new(b"secret".to_vec()))
            .expect("set key");
        let key_file = key_root.join(super::secret_file_name(&key));
        let key_file_str = key_file.to_str().expect("utf8 key");
        run_command("icacls", &[key_file_str, "/grant", "*S-1-1-0:(R)"]);
        assert!(matches!(
            key_store.get(&key),
            Err(PlatformError::Invalid(_))
        ));
        assert!(matches!(
            key_store.set(&key, &SecretBytes::new(b"other".to_vec())),
            Err(PlatformError::Invalid(_))
        ));
        assert!(matches!(
            key_store.delete(&key),
            Err(PlatformError::Invalid(_))
        ));
    }

    #[test]
    fn windows_rejects_unprotected_inherited_dacl() {
        let dir = tempdir().expect("tempdir");
        let root = dir.path().join("secrets");
        let _store =
            FileFallbackSecretStore::create(&root, passphrase("correct horse battery staple"))
                .expect("create");
        let root_str = root.to_str().expect("utf8 root");
        run_command("icacls", &[root_str, "/inheritance:e"]);
        assert!(matches!(
            FileFallbackSecretStore::open(&root, passphrase("correct horse battery staple")),
            Err(PlatformError::Invalid(_))
        ));
    }

    #[test]
    fn windows_rejects_reparse_root_and_reparse_key_file() {
        let dir = tempdir().expect("tempdir");
        let root = dir.path().join("secrets");
        let _store =
            FileFallbackSecretStore::create(&root, passphrase("correct horse battery staple"))
                .expect("create");
        let link = dir.path().join("secrets-link");
        let link_arg = format!("\"{}\"", link.to_str().expect("utf8 link"));
        let root_arg = format!("\"{}\"", root.to_str().expect("utf8 root"));
        run_command("cmd", &["/C", "mklink", "/J", &link_arg, &root_arg]);
        assert!(matches!(
            FileFallbackSecretStore::open(&link, passphrase("correct horse battery staple")),
            Err(PlatformError::Invalid(_))
        ));

        let key_root = dir.path().join("secrets-key-reparse");
        let key_store =
            FileFallbackSecretStore::create(&key_root, passphrase("correct horse battery staple"))
                .expect("create key store");
        let key = SecretKey::parse("host_identity").expect("key");
        let target_dir = dir.path().join("junction-target");
        std::fs::create_dir(&target_dir).expect("target dir");
        let key_link = key_root.join(super::secret_file_name(&key));
        let key_link_arg = format!("\"{}\"", key_link.to_str().expect("utf8 key link"));
        let target_arg = format!("\"{}\"", target_dir.to_str().expect("utf8 target"));
        run_command("cmd", &["/C", "mklink", "/J", &key_link_arg, &target_arg]);
        assert!(matches!(
            key_store.get(&key),
            Err(PlatformError::Invalid(_))
        ));
        assert!(matches!(
            key_store.set(&key, &SecretBytes::new(b"x".to_vec())),
            Err(PlatformError::Invalid(_))
        ));
        assert!(matches!(
            key_store.delete(&key),
            Err(PlatformError::Invalid(_))
        ));
    }

    #[test]
    fn windows_oversize_update_preserves_existing_and_cleans_temp() {
        let dir = tempdir().expect("tempdir");
        let root = dir.path().join("secrets");
        let store =
            FileFallbackSecretStore::create(&root, passphrase("correct horse battery staple"))
                .expect("create");
        let key = SecretKey::parse("host_identity").expect("key");
        store
            .set(&key, &SecretBytes::new(b"original".to_vec()))
            .expect("set");
        let too_large = SecretBytes::new(vec![0x55; super::MAX_SECRET_BYTES + 1]);
        assert!(matches!(
            store.set(&key, &too_large),
            Err(PlatformError::Invalid(_))
        ));
        assert_eq!(
            store
                .get(&key)
                .expect("get")
                .expect("present")
                .expose_secret(),
            b"original"
        );
        let entries = root_entries(&root);
        assert_eq!(entries.len(), 2);
        assert!(!entries.iter().any(|name| name.starts_with(".tmp-")));
    }
}
