//! Source: `typeorm-upstream/lib/typeorm.providers.ts`.

use crate::data_sources::common::{
    DataSourceTokenInput, get_data_source_token, get_repository_token,
};
use crate::data_sources::exceptions::SeaResult;
use crate::data_sources::interfaces::EntityClassOrSchema;
use crate::data_sources::sea_constants::DEFAULT_DATA_SOURCE_NAME;
use crate::data_sources::sea_core_module::SeaProvider;

pub fn create_sea_providers(
    entities: &[EntityClassOrSchema],
    data_source: Option<DataSourceTokenInput<'_>>,
) -> SeaResult<Vec<SeaProvider>> {
    let data_source = data_source.unwrap_or(DataSourceTokenInput::Name(DEFAULT_DATA_SOURCE_NAME));
    entities
        .iter()
        .map(|entity| {
            Ok(SeaProvider {
                provide: get_repository_token(Some(entity), data_source)?,
                use_factory: "RepositoryFactory".to_string(),
                inject: vec![get_data_source_token(data_source)],
                target_entity_schema: matches!(entity, EntityClassOrSchema::EntitySchema { .. })
                    .then(|| entity.name().to_string()),
            })
        })
        .collect()
}

pub use create_sea_providers as createSeaProviders;
