pub mod data_sources;

#[path = "sea.module.rs"]
mod sea_module;

pub use data_sources as legacy;
pub use data_sources::{Entity, EntityBase, entity};
pub use sea_module::{
    Repository, SeaModule, get_data_source_token, get_repository_token, getRepositoryToken,
};
pub use sea_orm;
