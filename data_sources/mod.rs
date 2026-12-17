//! Rust port of `@nestjs/typeorm`.
//!
//! Source baseline: `typeorm-upstream` commit
//! `017a7cf34b74773e99b3fb5d9b15c836604a9a34`.
//!
//! Upstream TypeORM relies on TypeScript decorators, runtime reflection, and
//! dynamic repository classes. Rust has no direct 1:1 TypeORM replacement, so
//! this crate preserves the NestJS module/provider/token lifecycle and uses
//! SeaORM as the ORM backend.

pub mod common;
pub mod data_source_name_registry;
pub mod entities_metadata_storage;
pub mod exceptions;
pub mod interfaces;
pub mod migrations;
pub mod sea_constants;
pub mod sea_core_module;
pub mod sea_module;
pub mod sea_providers;

pub use common::{
    AbstractRepository, Connection, DataSourceTokenInput, InjectConnection, InjectDataSource,
    InjectEntityManager, InjectRepository, generate_string, get_connection_token,
    get_custom_repository_token, get_data_source_name, get_data_source_prefix,
    get_data_source_token, get_entity_manager_token, get_repository_token, handle_retry,
};
pub use data_source_name_registry::DataSourceNameRegistry;
pub use entities_metadata_storage::EntitiesMetadataStorage;
pub use exceptions::{
    CircularDependencyException, DuplicateDataSourceException, SeaError, SeaResult,
};
pub use interfaces::{
    EntityClassOrSchema, SeaDataSourceFactory, SeaModuleAsyncOptions, SeaModuleOptions,
    SeaOptionsFactory,
};
pub use migrations::ensure_base_entity_columns;
pub use sea_constants::*;
pub use sea_core_module::{SeaCoreModule, SeaDynamicModule, SeaProvider};
pub use sea_macros::{Entity, EntityBase, entity};
pub use sea_module::SeaModule;
pub use sea_providers::create_sea_providers;
