#![allow(dead_code)]

use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

use tempfile::TempDir;
use veyra_core::error::VeyraError;
use veyra_core::model::ModelIdentity;
use veyra_core::ports::Clock;
use veyra_core::selection::VerifiedArtifact;
use veyra_core::testing::{FakeClock, FakeIdGenerator};
use veyra_core::time::Timestamp;
use veyra_storage::SqliteStorage;

pub fn clock() -> Arc<FakeClock> {
    Arc::new(FakeClock::new(UNIX_EPOCH + Duration::from_hours(490_896)))
}

pub fn ids() -> Arc<FakeIdGenerator> {
    Arc::new(FakeIdGenerator::new("test"))
}

pub fn now(clock: &FakeClock) -> Timestamp {
    Clock::now(clock)
}

pub fn verified_artifact(identity: &ModelIdentity) -> VerifiedArtifact {
    VerifiedArtifact {
        path: identity.artifact_path.clone(),
        size_bytes: identity.artifact_size_bytes,
        sha256: identity.artifact_sha256.clone(),
        hash_source: identity.hash_source,
    }
}

pub fn memory_storage() -> Result<(SqliteStorage, Arc<FakeClock>, Arc<FakeIdGenerator>), VeyraError>
{
    let clock = clock();
    let ids = ids();
    let storage = SqliteStorage::open_in_memory(clock.clone(), ids.clone())?;
    Ok((storage, clock, ids))
}

pub fn file_storage(
    dir: &TempDir,
) -> Result<(SqliteStorage, Arc<FakeClock>, Arc<FakeIdGenerator>), VeyraError> {
    let clock = clock();
    let ids = ids();
    let storage = SqliteStorage::open(dir.path().join("veyra.db"), clock.clone(), ids.clone())?;
    Ok((storage, clock, ids))
}
