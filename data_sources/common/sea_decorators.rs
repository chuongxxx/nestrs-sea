//! Source: `typeorm-upstream/lib/common/typeorm.decorators.ts`.

use crate::data_sources::interfaces::{EntityClassOrSchema, SeaModuleOptions};
use crate::data_sources::sea_constants::DEFAULT_DATA_SOURCE_NAME;

use super::{get_data_source_token, get_entity_manager_token, get_repository_token};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InjectionDescriptor {
    pub token: String,
}

#[derive(Clone, Copy)]
pub enum DataSourceTokenInput<'a> {
    Name(&'a str),
    Options(&'a SeaModuleOptions),
}

impl Default for DataSourceTokenInput<'_> {
    fn default() -> Self {
        Self::Name(DEFAULT_DATA_SOURCE_NAME)
    }
}

impl<'a> From<&'a str> for DataSourceTokenInput<'a> {
    fn from(value: &'a str) -> Self {
        Self::Name(value)
    }
}

impl<'a> From<&'a SeaModuleOptions> for DataSourceTokenInput<'a> {
    fn from(value: &'a SeaModuleOptions) -> Self {
        Self::Options(value)
    }
}

pub fn inject_repository(
    entity: &EntityClassOrSchema,
    data_source: Option<&str>,
) -> InjectionDescriptor {
    InjectionDescriptor {
        token: get_repository_token(
            Some(entity),
            data_source.unwrap_or(DEFAULT_DATA_SOURCE_NAME).into(),
        )
        .expect("repository token should be valid"),
    }
}

pub fn inject_data_source(data_source: Option<DataSourceTokenInput<'_>>) -> InjectionDescriptor {
    InjectionDescriptor {
        token: get_data_source_token(data_source.unwrap_or_default()),
    }
}

pub fn inject_connection(data_source: Option<DataSourceTokenInput<'_>>) -> InjectionDescriptor {
    inject_data_source(data_source)
}

pub fn inject_entity_manager(data_source: Option<DataSourceTokenInput<'_>>) -> InjectionDescriptor {
    InjectionDescriptor {
        token: get_entity_manager_token(data_source.unwrap_or_default()),
    }
}

#[allow(non_snake_case)]
pub fn InjectRepository(
    entity: &EntityClassOrSchema,
    data_source: Option<&str>,
) -> InjectionDescriptor {
    inject_repository(entity, data_source)
}

#[allow(non_snake_case)]
pub fn InjectDataSource(data_source: Option<DataSourceTokenInput<'_>>) -> InjectionDescriptor {
    inject_data_source(data_source)
}

#[allow(non_snake_case)]
pub fn InjectConnection(data_source: Option<DataSourceTokenInput<'_>>) -> InjectionDescriptor {
    inject_connection(data_source)
}

#[allow(non_snake_case)]
pub fn InjectEntityManager(data_source: Option<DataSourceTokenInput<'_>>) -> InjectionDescriptor {
    inject_entity_manager(data_source)
}
