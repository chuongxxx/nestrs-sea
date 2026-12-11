use nest_sea::data_sources::{
    DataSourceNameRegistry, DataSourceTokenInput, EntitiesMetadataStorage, EntityClassOrSchema,
    SeaCoreModule, SeaModule, SeaModuleAsyncOptions, SeaModuleOptions, SeaProvider,
    get_data_source_prefix, get_data_source_token, get_entity_manager_token, get_repository_token,
};

struct Photo;
struct PhotoRepository;

static TEST_STATE: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn token_helpers_match_upstream_naming_rules() {
    let _guard = TEST_STATE.lock().expect("test state lock");
    let photo = EntityClassOrSchema::of::<Photo>();
    let schema = EntityClassOrSchema::schema_with_target("PhotoSchema", "Photo");
    let repository = EntityClassOrSchema::repository::<PhotoRepository>();

    assert_eq!(
        get_repository_token(Some(&photo), DataSourceTokenInput::Name("default")).unwrap(),
        "PhotoRepository"
    );
    assert_eq!(
        get_repository_token(Some(&photo), DataSourceTokenInput::Name("albums")).unwrap(),
        "albums_PhotoRepository"
    );
    assert_eq!(
        get_repository_token(Some(&schema), DataSourceTokenInput::Name("default")).unwrap(),
        "PhotoRepository"
    );
    assert_eq!(
        get_repository_token(Some(&repository), DataSourceTokenInput::Name("albums")).unwrap(),
        "albums_PhotoRepository"
    );
    assert_eq!(
        get_data_source_token(DataSourceTokenInput::Name("default")),
        "DataSource"
    );
    assert_eq!(
        get_data_source_token(DataSourceTokenInput::Name("albums")),
        "albumsDataSource"
    );
    assert_eq!(
        get_entity_manager_token(DataSourceTokenInput::Name("albums")),
        "albumsEntityManager"
    );
    assert_eq!(
        get_data_source_prefix(DataSourceTokenInput::Name("albums")),
        "albums_"
    );
}

#[test]
fn for_feature_registers_repository_providers_and_entity_metadata() {
    let _guard = TEST_STATE.lock().expect("test state lock");
    EntitiesMetadataStorage::clear();
    let entities = vec![EntityClassOrSchema::of::<Photo>()];

    let module =
        SeaModule::for_feature(entities.clone(), Some(DataSourceTokenInput::Name("albums")))
            .expect("feature module should build");

    assert_eq!(module.module, "SeaModule");
    assert_eq!(module.providers.len(), 1);
    assert_eq!(module.providers[0].provide, "albums_PhotoRepository");
    assert_eq!(module.providers[0].inject, vec!["albumsDataSource"]);
    assert_eq!(module.exports, vec!["albums_PhotoRepository"]);
    assert_eq!(
        EntitiesMetadataStorage::get_entities_by_data_source("albums"),
        entities
    );
}

#[test]
fn duplicate_data_source_registry_rejects_reused_names() {
    let _guard = TEST_STATE.lock().expect("test state lock");
    DataSourceNameRegistry::clear();

    SeaCoreModule::for_root(SeaModuleOptions::named("albums"))
        .expect("first named data source should register");
    let error = SeaCoreModule::for_root(SeaModuleOptions::named("albums"))
        .expect_err("duplicate name should fail");

    assert!(error.to_string().contains("\"albums\""));
    DataSourceNameRegistry::clear();
}

#[test]
fn for_root_name_argument_overrides_options_name() {
    let _guard = TEST_STATE.lock().expect("test state lock");
    DataSourceNameRegistry::clear();
    let module = SeaModule::for_root(Some(SeaModuleOptions::named("ignored")), Some("real"))
        .expect("root module should build");

    assert_eq!(module.module, "SeaModule");
    assert_eq!(module.imports, vec!["SeaCoreModule"]);
    assert!(DataSourceNameRegistry::has("real"));
    assert!(!DataSourceNameRegistry::has("ignored"));
    DataSourceNameRegistry::clear();
}

#[test]
fn async_options_shape_matches_upstream_branches() {
    let _guard = TEST_STATE.lock().expect("test state lock");
    DataSourceNameRegistry::clear();
    let module = SeaCoreModule::for_root_async(SeaModuleAsyncOptions {
        name: Some("async".to_string()),
        imports: vec!["DatabaseModule".to_string()],
        use_factory: Some(std::sync::Arc::new(SeaModuleOptions::default)),
        inject: vec!["ConfigService".to_string()],
        extra_providers: vec![SeaProvider::value("Extra", "extra")],
        ..Default::default()
    })
    .expect("async root module should build");

    assert_eq!(module.module, "SeaCoreModule");
    assert_eq!(module.imports, vec!["DatabaseModule"]);
    assert!(module.exports.contains(&"asyncDataSource".to_string()));
    assert!(module.exports.contains(&"asyncEntityManager".to_string()));
    assert!(
        module
            .providers
            .iter()
            .any(|provider| provider.provide == "SeaModuleOptions"
                && provider.use_factory == "useFactory"
                && provider.inject == vec!["ConfigService"])
    );
    assert!(
        module
            .providers
            .iter()
            .any(|provider| provider.provide == "Extra")
    );
    DataSourceNameRegistry::clear();
}
