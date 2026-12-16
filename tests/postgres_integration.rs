use nest_core::{
    NestFactory, NestFactoryOptions,
    interfaces::module_definition_interface::{
        AsyncModuleOptions, ModuleDefinition, ModuleMetadata,
    },
};
use nest_sea::{Repository, SeaModule, get_repository_token};
use sea_orm::{
    ConnectOptions, ConnectionTrait, Database, DbBackend, Statement, entity::prelude::*,
    sqlx::postgres::PgConnectOptions,
};
use std::time::{SystemTime, UNIX_EPOCH};

mod record {
    use super::*;
    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "fixture_record")]
    pub struct Model {
        #[sea_orm(primary_key, auto_increment = false)]
        pub id: i32,
        pub label: String,
    }
    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}
    impl ActiveModelBehavior for ActiveModel {}
}

#[derive(Default)]
struct Root;

#[tokio::test]
#[ignore = "requires explicit disposable loopback PostgreSQL fixture; see README"]
async fn named_sea_repository_reads_an_owned_postgres_schema() {
    let url = std::env::var("NESTRS_SEA_POSTGRES_URL").expect("configure disposable PostgreSQL");
    assert!(
        (url.starts_with("postgres://") || url.starts_with("postgresql://"))
            && !url.contains(['?', '#']),
        "provide a PostgreSQL URL without query or fragment"
    );
    let parsed = url
        .parse::<PgConnectOptions>()
        .expect("parse PostgreSQL URL");
    assert!(
        matches!(parsed.get_host(), "127.0.0.1" | "::1")
            && parsed.get_socket().is_none()
            && parsed.get_database() == Some("nestrs_sea_test")
            && parsed.get_username() == "nestrs_test",
        "use a disposable loopback database named nestrs_sea_test and user nestrs_test"
    );

    let admin = Database::connect(&url)
        .await
        .expect("connect to disposable PostgreSQL");
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let schema = format!("nestrs_sea_{}_{}", std::process::id(), stamp);
    // This identifier is generated locally from decimal integers.
    admin
        .execute_unprepared(&format!("CREATE SCHEMA \"{schema}\""))
        .await
        .expect("create isolated schema");
    let mut options = ConnectOptions::new(url);
    options.max_connections(1).set_schema_search_path(&schema);

    let result: Result<(), String> = async {
        let mut root = ModuleMetadata::new::<Root>("SeaPostgresFixture");
        root.imports.push(SeaModule::for_root_async_named(
            Some("postgres-audit"),
            AsyncModuleOptions::useFactory(vec![], move |_| {
                let options = options.clone();
                async move {
                    let db = Database::connect(options)
                        .await
                        .map_err(|e| e.to_string())?;
                    db.execute_unprepared(
                        "CREATE TABLE fixture_record(id INTEGER PRIMARY KEY, label TEXT NOT NULL)",
                    )
                    .await
                    .map_err(|e| e.to_string())?;
                    db.execute(Statement::from_sql_and_values(
                        DbBackend::Postgres,
                        "INSERT INTO fixture_record (id, label) VALUES ($1, $2)",
                        [1i32.into(), "postgres".into()],
                    ))
                    .await
                    .map_err(|e| e.to_string())?;
                    Ok(db)
                }
            }),
        ));
        root.imports
            .push(SeaModule::for_feature::<record::Entity>(Some(
                "postgres-audit",
            )));
        let app = NestFactory::createApplicationContext(
            ModuleDefinition::dynamic_module(root),
            NestFactoryOptions::default(),
        )
        .await?;
        let repo = app
            .get(
                &get_repository_token::<record::Entity>(Some("postgres-audit")),
                None,
            )?
            .one()?
            .downcast::<Repository<record::Entity>>()
            .map_err(|_| "wrong test repository")?;
        let fetched = repo
            .find()
            .one(repo.connection())
            .await
            .map_err(|e| e.to_string());
        app.close(None).await?;
        if fetched?.is_none_or(|row| row.label != "postgres") {
            return Err("named repository did not read the expected row".into());
        }
        Ok(())
    }
    .await;
    admin
        .execute_unprepared(&format!("DROP SCHEMA \"{schema}\" CASCADE"))
        .await
        .expect("remove owned isolated schema");
    result.unwrap();
}
