//! Source: `typeorm-upstream/lib/typeorm.module.ts`.

use crate::data_sources::common::DataSourceTokenInput;
use crate::data_sources::entities_metadata_storage::EntitiesMetadataStorage;
use crate::data_sources::exceptions::SeaResult;
use crate::data_sources::interfaces::{
    EntityClassOrSchema, SeaModuleAsyncOptions, SeaModuleOptions,
};
use crate::data_sources::sea_constants::DEFAULT_DATA_SOURCE_NAME;
use crate::data_sources::sea_core_module::{SeaCoreModule, SeaDynamicModule};
use crate::data_sources::sea_providers::create_sea_providers;

pub struct SeaModule;

impl SeaModule {
    pub fn for_root(
        options: Option<SeaModuleOptions>,
        name: Option<&str>,
    ) -> SeaResult<SeaDynamicModule> {
        let mut resolved_options = options.unwrap_or_default();
        if let Some(name) = name {
            resolved_options.name = Some(name.to_string());
        }
        let core = SeaCoreModule::for_root(resolved_options)?;
        Ok(SeaDynamicModule {
            module: "SeaModule".to_string(),
            imports: vec![core.module],
            providers: Vec::new(),
            exports: Vec::new(),
            global: false,
        })
    }

    pub fn for_feature(
        entities: Vec<EntityClassOrSchema>,
        data_source: Option<DataSourceTokenInput<'_>>,
    ) -> SeaResult<SeaDynamicModule> {
        let data_source =
            data_source.unwrap_or(DataSourceTokenInput::Name(DEFAULT_DATA_SOURCE_NAME));
        let providers = create_sea_providers(&entities, Some(data_source))?;
        let data_source_name = match data_source {
            DataSourceTokenInput::Name(name) => name.to_string(),
            DataSourceTokenInput::Options(options) => options
                .name
                .clone()
                .unwrap_or_else(|| DEFAULT_DATA_SOURCE_NAME.to_string()),
        };
        EntitiesMetadataStorage::add_entities_by_data_source(data_source_name, entities);
        Ok(SeaDynamicModule {
            module: "SeaModule".to_string(),
            imports: Vec::new(),
            exports: providers
                .iter()
                .map(|provider| provider.provide.clone())
                .collect(),
            providers,
            global: false,
        })
    }

    pub fn for_root_async(options: SeaModuleAsyncOptions) -> SeaResult<SeaDynamicModule> {
        let core = SeaCoreModule::for_root_async(options)?;
        Ok(SeaDynamicModule {
            module: "SeaModule".to_string(),
            imports: vec![core.module],
            providers: Vec::new(),
            exports: Vec::new(),
            global: false,
        })
    }
}
