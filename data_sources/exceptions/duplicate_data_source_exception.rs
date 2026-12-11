//! Source: `typeorm-upstream/lib/exceptions/duplicate-data-source.exception.ts`.

use crate::data_sources::sea_constants::DEFAULT_DATA_SOURCE_NAME;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{message}")]
pub struct DuplicateDataSourceException {
    data_source_name: String,
    message: String,
}

impl DuplicateDataSourceException {
    pub fn new(data_source_name: impl Into<String>) -> Self {
        let data_source_name = data_source_name.into();
        let descriptor = if data_source_name == DEFAULT_DATA_SOURCE_NAME {
            "default (unnamed)".to_string()
        } else {
            format!("\"{data_source_name}\"")
        };
        Self {
            data_source_name,
            message: format!(
                "A data source with the {descriptor} name is already registered. Multiple data \
                 sources must be registered with unique names; otherwise, they will override each \
                 other. Please assign a unique \"name\" property to each \
                 SeaModule.forRoot()/forRootAsync() registration."
            ),
        }
    }

    pub fn data_source_name(&self) -> &str {
        &self.data_source_name
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}
