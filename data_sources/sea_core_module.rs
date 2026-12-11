//! Source: `typeorm-upstream/lib/typeorm-core.module.ts`.

use sea_orm::{ConnectOptions, Database, DatabaseConnection};

use crate::data_sources::common::{
    DataSourceTokenInput, generate_string, get_data_source_name, get_data_source_token,
    get_entity_manager_token, handle_retry,
};
use crate::data_sources::data_source_name_registry::DataSourceNameRegistry;
use crate::data_sources::entities_metadata_storage::EntitiesMetadataStorage;
use crate::data_sources::exceptions::{SeaError, SeaResult};
use crate::data_sources::interfaces::{
    SeaDataSourceFactory, SeaModuleAsyncOptions, SeaModuleOptions,
};
use crate::data_sources::sea_constants::{SEA_MODULE_ID, SEA_MODULE_OPTIONS};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeaProvider {
    pub provide: String,
    pub use_factory: String,
    pub inject: Vec<String>,
    pub target_entity_schema: Option<String>,
}

impl SeaProvider {
    pub fn value(provide: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            provide: provide.into(),
            use_factory: value.into(),
            inject: Vec::new(),
            target_entity_schema: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeaDynamicModule {
    pub module: String,
    pub imports: Vec<String>,
    pub providers: Vec<SeaProvider>,
    pub exports: Vec<String>,
    pub global: bool,
}

impl SeaDynamicModule {
    pub fn new(module: impl Into<String>) -> Self {
        Self {
            module: module.into(),
            imports: Vec::new(),
            providers: Vec::new(),
            exports: Vec::new(),
            global: false,
        }
    }
}

pub struct SeaCoreModule {
    options: SeaModuleOptions,
    data_source: Option<DatabaseConnection>,
}

impl SeaCoreModule {
    pub fn new(options: SeaModuleOptions) -> Self {
        Self {
            options,
            data_source: None,
        }
    }

    pub async fn initialize(&mut self) -> SeaResult<&DatabaseConnection> {
        if self.data_source.is_none() {
            let data_source = Self::create_data_source_factory(self.options.clone(), None).await?;
            self.data_source = Some(data_source);
        }
        Ok(self
            .data_source
            .as_ref()
            .expect("data source should be initialized"))
    }

    pub fn data_source(&self) -> Option<&DatabaseConnection> {
        self.data_source.as_ref()
    }

    pub fn is_initialized(&self) -> bool {
        self.data_source.is_some()
    }

    pub fn for_root(options: SeaModuleOptions) -> SeaResult<SeaDynamicModule> {
        DataSourceNameRegistry::register(get_data_source_name(&options.name))?;
        let data_source_provider = Self::create_data_source_provider(&options);
        let entity_manager_provider = Self::create_entity_manager_provider(&options);
        Ok(SeaDynamicModule {
            module: "SeaCoreModule".to_string(),
            imports: Vec::new(),
            providers: vec![
                entity_manager_provider.clone(),
                data_source_provider.clone(),
                SeaProvider::value(SEA_MODULE_OPTIONS, "options"),
            ],
            exports: vec![
                entity_manager_provider.provide,
                data_source_provider.provide,
            ],
            global: true,
        })
    }

    pub fn for_root_async(options: SeaModuleAsyncOptions) -> SeaResult<SeaDynamicModule> {
        if let Some(name) = &options.name {
            DataSourceNameRegistry::register(name)?;
        }
        let probe_options = SeaModuleOptions {
            name: options.name.clone(),
            ..SeaModuleOptions::default()
        };
        let data_source_provider = Self::create_data_source_provider(&probe_options);
        let entity_manager_provider = Self::create_entity_manager_provider(&probe_options);
        let mut providers = Self::create_async_providers(&options);
        providers.extend([
            entity_manager_provider.clone(),
            data_source_provider.clone(),
            SeaProvider::value(SEA_MODULE_ID, generate_string()),
        ]);
        providers.extend(options.extra_providers.clone());
        Ok(SeaDynamicModule {
            module: "SeaCoreModule".to_string(),
            imports: options.imports.clone(),
            providers,
            exports: vec![
                entity_manager_provider.provide,
                data_source_provider.provide,
            ],
            global: true,
        })
    }

    pub async fn on_application_shutdown(&mut self) -> SeaResult<()> {
        if let Some(data_source) = self.data_source.take() {
            data_source.close().await.map_err(SeaError::from)?;
        }
        DataSourceNameRegistry::unregister(get_data_source_name(&self.options.name));
        Ok(())
    }

    pub fn create_async_providers(options: &SeaModuleAsyncOptions) -> Vec<SeaProvider> {
        let mut providers = vec![Self::create_async_options_provider(options)];
        if options.use_factory.is_none()
            && options.use_existing.is_none()
            && let Some(use_class) = &options.use_class
        {
            providers.push(SeaProvider::value(use_class, "useClass"));
        }
        providers
    }

    pub fn create_async_options_provider(options: &SeaModuleAsyncOptions) -> SeaProvider {
        if options.use_factory.is_some() {
            return SeaProvider {
                provide: SEA_MODULE_OPTIONS.to_string(),
                use_factory: "useFactory".to_string(),
                inject: options.inject.clone(),
                target_entity_schema: None,
            };
        }
        let inject = options
            .use_class
            .clone()
            .or_else(|| options.use_existing.clone())
            .into_iter()
            .collect();
        SeaProvider {
            provide: SEA_MODULE_OPTIONS.to_string(),
            use_factory: "createSeaOptions".to_string(),
            inject,
            target_entity_schema: None,
        }
    }

    pub fn create_entity_manager_provider(options: &SeaModuleOptions) -> SeaProvider {
        SeaProvider {
            provide: get_entity_manager_token(DataSourceTokenInput::Options(options)),
            use_factory: "EntityManagerFactory".to_string(),
            inject: vec![get_data_source_token(DataSourceTokenInput::Options(
                options,
            ))],
            target_entity_schema: None,
        }
    }

    pub fn create_data_source_provider(options: &SeaModuleOptions) -> SeaProvider {
        SeaProvider {
            provide: get_data_source_token(DataSourceTokenInput::Options(options)),
            use_factory: "DataSourceFactory".to_string(),
            inject: Vec::new(),
            target_entity_schema: None,
        }
    }

    pub async fn create_data_source_factory(
        options: SeaModuleOptions,
        data_source_factory: Option<SeaDataSourceFactory>,
    ) -> SeaResult<DatabaseConnection> {
        let data_source_token = get_data_source_name(&options.name);
        let retry_attempts = options.retry_attempts;
        let retry_delay_ms = options.retry_delay_ms;
        let verbose_retry_log = options.verbose_retry_log;
        handle_retry(
            retry_attempts,
            retry_delay_ms,
            &data_source_token.clone(),
            verbose_retry_log,
            || {
                let options = options.clone();
                let data_source_factory = data_source_factory.clone();
                let data_source_token = data_source_token.clone();
                async move {
                    let connect_options = build_connect_options(&options)?;
                    if options.auto_load_entities {
                        let _ = EntitiesMetadataStorage::get_entities_by_data_source(
                            data_source_token.clone(),
                        );
                    }
                    if options.manual_initialization {
                        return Err(SeaError::Message(
                            "manualInitialization requires caller-created DatabaseConnection in Rust"
                                .to_string(),
                        ));
                    }
                    match data_source_factory {
                        Some(factory) => factory(connect_options).await.map_err(SeaError::from),
                        None => Database::connect(connect_options)
                            .await
                            .map_err(SeaError::from),
                    }
                }
            },
            options
                .to_retry
                .clone()
                .map(|to_retry| move |error: &SeaError| match error {
                    SeaError::DataSource(error) => to_retry(error),
                    _ => true,
                }),
        )
        .await
    }
}

fn build_connect_options(options: &SeaModuleOptions) -> SeaResult<ConnectOptions> {
    if let Some(connect_options) = &options.connect_options {
        return Ok(connect_options.clone());
    }
    let url = options.url.clone().ok_or_else(|| {
        SeaError::Message("SeaModuleOptions requires either url or connect_options".to_string())
    })?;
    Ok(ConnectOptions::new(url))
}
