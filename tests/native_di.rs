use nest_core::{
    Injectable, Module, NestFactory, NestFactoryOptions,
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::AsyncModuleOptions,
};
use nest_sea::{Repository, SeaModule, get_data_source_token};
use sea_orm::{
    ConnectOptions, ConnectionTrait, Database, DatabaseConnection, Statement, entity::prelude::*,
};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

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
struct TestOptions(AtomicUsize);
#[Injectable]
impl TestOptions {}
#[derive(Default)]
#[Module(providers = [TestOptions], exports = [TestOptions])]
struct Config;

async fn create_fixture(
    label: &'static str,
    cfg: Arc<TestOptions>,
) -> Result<DatabaseConnection, String> {
    cfg.0.fetch_add(1, Ordering::SeqCst);
    let mut options = ConnectOptions::new("sqlite::memory:");
    options.max_connections(1);
    let db = Database::connect(options)
        .await
        .map_err(|err| err.to_string())?;
    db.execute_unprepared(
        "CREATE TABLE fixture_record(id INTEGER PRIMARY KEY NOT NULL, label TEXT NOT NULL)",
    )
    .await
    .map_err(|err| err.to_string())?;
    db.execute(Statement::from_sql_and_values(
        sea_orm::DbBackend::Sqlite,
        "INSERT INTO fixture_record (id, label) VALUES (?, ?)",
        [1i32.into(), label.into()],
    ))
    .await
    .map_err(|err| err.to_string())?;
    Ok(db)
}

fn named_source() -> nest_core::interfaces::module_definition_interface::ModuleDefinition {
    let mut options = AsyncModuleOptions::useExisting(InjectionToken::of::<TestOptions>(), |cfg| {
        create_fixture("replica", cfg)
    });
    use nest_core::interfaces::module_definition_interface::NativeModule;
    options.imports.push(Config::definition());
    SeaModule::for_root_async_named(Some("replica"), options)
}

struct Reader {
    primary: Arc<Repository<record::Entity>>,
    secondary: Arc<Repository<record::Entity>>,
    named_source: Arc<DatabaseConnection>,
}
#[Injectable]
impl Reader {
    fn new(
        #[InjectRepository(record::Entity)] primary: Arc<Repository<record::Entity>>,
        #[InjectRepository(record::Entity, "replica")] secondary: Arc<Repository<record::Entity>>,
        #[Inject(token = get_data_source_token(Some("replica")))] named_source: Arc<
            DatabaseConnection,
        >,
    ) -> Self {
        Self {
            primary,
            secondary,
            named_source,
        }
    }
}

#[derive(Default)]
#[Module(imports = [SeaModule::forFeature::<record::Entity>(None), SeaModule::forFeature::<record::Entity>(Some("replica"))], providers = [Reader], exports = [Reader])]
struct Feature;

#[derive(Default)]
#[Module(imports = [
    Config,
    SeaModule::forRootAsync({
        imports: [Config],
        inject: [TestOptions],
        useFactory: async move |cfg: Arc<TestOptions>| -> Result<DatabaseConnection, String> { create_fixture("primary", cfg).await },
    }),
    named_source(),
    Feature,
])]
struct Root;

#[tokio::test]
async fn bootstraps_and_injects_isolated_repositories_without_schema_management() {
    let app = NestFactory::createApplicationContext(Root, NestFactoryOptions::embedded())
        .await
        .unwrap();
    let reader = app
        .get(&InjectionToken::of::<Reader>(), None)
        .unwrap()
        .one()
        .unwrap()
        .downcast::<Reader>()
        .unwrap();
    let cfg = app
        .get(&InjectionToken::of::<TestOptions>(), None)
        .unwrap()
        .one()
        .unwrap()
        .downcast::<TestOptions>()
        .unwrap();
    assert_eq!(cfg.0.load(Ordering::SeqCst), 2);
    let read = reader
        .primary
        .find()
        .one(reader.primary.connection())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(read.label, "primary");
    let read = reader
        .secondary
        .find()
        .one(reader.secondary.connection())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(read.label, "replica");
    assert!(std::ptr::eq(
        reader.secondary.connection(),
        &*reader.named_source
    ));
    app.close(None).await.unwrap();
    assert!(reader.named_source.ping().await.is_err());
    assert!(reader.primary.connection().ping().await.is_err());
}

#[derive(Default)]
#[Module(imports = [
    SeaModule::forRootAsync({
        useFactory: async move || -> Result<DatabaseConnection, String> {
            Database::connect("sqlite::memory:").await.map_err(|error| error.to_string())
        },
    }),
    SeaModule::for_feature::<record::Entity>(Some("unknown")),
])]
struct UnknownSource;

#[tokio::test]
async fn unknown_named_repository_fails_without_falling_back_to_default() {
    let result =
        NestFactory::createApplicationContext(UnknownSource, NestFactoryOptions::embedded()).await;
    let error = result
        .err()
        .expect("unknown repository connection must prevent boot");
    assert!(error.contains("unknown"), "{error}");
}

struct AbsentConfig;
#[derive(Default)]
#[Module(imports = [SeaModule::forRootAsync({
    inject: [AbsentConfig],
    useFactory: async move |_: Arc<AbsentConfig>| -> Result<DatabaseConnection, String> {
        panic!("missing dependency must prevent invoking the factory")
    },
})])]
struct MissingConfig;

#[tokio::test]
async fn missing_async_factory_dependency_fails_before_invoking_factory() {
    let result =
        NestFactory::createApplicationContext(MissingConfig, NestFactoryOptions::embedded()).await;
    let error = result.err().expect("missing dependency must prevent boot");
    assert!(error.contains("AbsentConfig"), "{error}");
}
