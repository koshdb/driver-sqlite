//! SQLite sessions for the Kosh driver protocol.
use anyhow::{Result, ensure};
use database_domain::{ConnectionProfile, EngineKind};
pub use database_drivers::{
    DatabaseSession, sample_playground_datasets, session_manager, spatial_and_type_codecs,
};
use std::sync::Arc;

pub mod sqlite_driver;

/// Reject unrelated profiles before opening a file or contacting a server.
pub async fn open(profile: &ConnectionProfile) -> Result<Arc<dyn DatabaseSession>> {
    ensure!(
        matches!(profile.engine, EngineKind::Sqlite),
        "Expected a SQLite profile"
    );
    session_manager::ensure_tls_crypto_provider();
    let session = sqlite_driver::SqliteSession::connect(profile).await?;
    Ok(Arc::new(session))
}
