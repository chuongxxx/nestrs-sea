pub mod data_sources;

#[path = "sea.module.rs"]
mod sea_module;

pub use data_sources as legacy;
pub use data_sources::{Entity, entity};
pub use sea_module::SeaModule;
pub use sea_orm;
