use nest_sea::data_sources::{DataSourceNameRegistry, SeaCoreModule, SeaModuleOptions};
use sea_orm::{ConnectionTrait, DbBackend, Statement};

const POSTGRES_URL: &str = "postgres://postgres:AnyPassword@localhost:5432/postgres";

#[tokio::test]
async fn sea_core_module_connects_to_local_postgres_and_runs_queries() {
    DataSourceNameRegistry::clear();
    let mut module = SeaCoreModule::new(SeaModuleOptions::named("pg_live").with_url(
        std::env::var("NESTRS_SEA_POSTGRES_URL").unwrap_or_else(|_| POSTGRES_URL.to_string()),
    ));

    module
        .initialize()
        .await
        .expect("local postgres data source should initialize");
    assert!(module.is_initialized());
    let db = module
        .data_source()
        .expect("data source should be available")
        .clone();

    db.execute(Statement::from_string(
        DbBackend::Postgres,
        "DROP TABLE IF EXISTS nestrs_sea_live_photos".to_string(),
    ))
    .await
    .expect("drop old test table");
    db.execute(Statement::from_string(
        DbBackend::Postgres,
        "CREATE TABLE nestrs_sea_live_photos (
            id SERIAL PRIMARY KEY,
            name TEXT NOT NULL
        )"
        .to_string(),
    ))
    .await
    .expect("create test table");
    db.execute(Statement::from_string(
        DbBackend::Postgres,
        "INSERT INTO nestrs_sea_live_photos (name) VALUES ('first-photo')".to_string(),
    ))
    .await
    .expect("insert test row");

    let row = db
        .query_one(Statement::from_string(
            DbBackend::Postgres,
            "SELECT name FROM nestrs_sea_live_photos WHERE id = 1".to_string(),
        ))
        .await
        .expect("select query should succeed")
        .expect("inserted row should exist");
    let name: String = row.try_get("", "name").expect("name column should decode");
    assert_eq!(name, "first-photo");

    db.execute(Statement::from_string(
        DbBackend::Postgres,
        "DROP TABLE nestrs_sea_live_photos".to_string(),
    ))
    .await
    .expect("cleanup test table");

    module
        .on_application_shutdown()
        .await
        .expect("shutdown should close data source");
    assert!(!module.is_initialized());
    DataSourceNameRegistry::clear();
}
