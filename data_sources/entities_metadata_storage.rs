//! Source: `typeorm-upstream/lib/entities-metadata.storage.ts`.

use std::collections::HashMap;
use std::sync::Mutex;

use once_cell::sync::Lazy;

use crate::data_sources::common::get_data_source_name;
use crate::data_sources::interfaces::{EntityClassOrSchema, SeaModuleOptions};
use crate::data_sources::sea_constants::DEFAULT_DATA_SOURCE_NAME;

static STORAGE: Lazy<Mutex<HashMap<String, Vec<EntityClassOrSchema>>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataSourceToken {
    Name(String),
    Options(SeaModuleOptionsToken),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeaModuleOptionsToken {
    pub name: Option<String>,
}

impl From<&str> for DataSourceToken {
    fn from(value: &str) -> Self {
        Self::Name(value.to_string())
    }
}

impl From<String> for DataSourceToken {
    fn from(value: String) -> Self {
        Self::Name(value)
    }
}

impl From<&SeaModuleOptions> for DataSourceToken {
    fn from(value: &SeaModuleOptions) -> Self {
        Self::Options(SeaModuleOptionsToken {
            name: value.name.clone(),
        })
    }
}

impl DataSourceToken {
    pub fn name(&self) -> String {
        match self {
            Self::Name(name) => name.clone(),
            Self::Options(options) => get_data_source_name(&options.name),
        }
    }
}

pub struct EntitiesMetadataStorage;

impl EntitiesMetadataStorage {
    pub fn add_entities_by_data_source(
        data_source: impl Into<DataSourceToken>,
        entities: Vec<EntityClassOrSchema>,
    ) {
        let data_source_token = data_source.into().name();
        if data_source_token.is_empty() {
            return;
        }
        let mut storage = STORAGE.lock().expect("entities metadata storage lock");
        let collection = storage.entry(data_source_token).or_default();
        for entity in entities {
            if !collection.contains(&entity) {
                collection.push(entity);
            }
        }
    }

    pub fn get_entities_by_data_source(
        data_source: impl Into<DataSourceToken>,
    ) -> Vec<EntityClassOrSchema> {
        let data_source_token = data_source.into().name();
        if data_source_token.is_empty() {
            return Vec::new();
        }
        STORAGE
            .lock()
            .expect("entities metadata storage lock")
            .get(&data_source_token)
            .cloned()
            .unwrap_or_default()
    }

    pub fn clear() {
        STORAGE
            .lock()
            .expect("entities metadata storage lock")
            .clear();
    }

    pub fn default_entities() -> Vec<EntityClassOrSchema> {
        Self::get_entities_by_data_source(DEFAULT_DATA_SOURCE_NAME)
    }
}
