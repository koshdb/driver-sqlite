use database_drivers::worker;
use kosh_driver_sqlite::open;

#[tokio::main(flavor = "current_thread")]
async fn main() -> anyhow::Result<()> {
    worker::serve(
        |profile| Box::pin(open(profile)),
        Some(|profile| {
            Box::pin(async move {
                let db = kosh_driver_sqlite::sqlite_driver::SqliteSession::connect_local(profile)
                    .await?;
                Ok(std::sync::Arc::new(db)
                    as std::sync::Arc<dyn database_drivers::DatabaseSession>)
            })
        }),
    )
    .await
}
