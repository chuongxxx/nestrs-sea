use nest_core::{
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::{ModuleDefinition, ModuleMetadata, NativeProvider},
};
use nest_store_kit::{MySqlExecutor, PgExecutor};
use sea_orm::{DatabaseConnection, SqlxMySqlConnector, SqlxPostgresConnector};
use std::sync::Arc;

#[derive(Default)]
pub struct SeaModule;

impl SeaModule {
    pub fn for_root(connection: DatabaseConnection) -> ModuleDefinition {
        let token = InjectionToken::of::<DatabaseConnection>();
        let mut module = ModuleMetadata::new::<Self>("SeaModule");
        module.providers.push(NativeProvider::value(
            token.clone(),
            "DatabaseConnection",
            Arc::new(connection),
        ));
        module.exports.push(token);
        ModuleDefinition::dynamic_module(module)
    }

    pub fn for_postgres(executor: &PgExecutor) -> ModuleDefinition {
        Self::for_root(SqlxPostgresConnector::from_sqlx_postgres_pool(
            executor.pool().clone(),
        ))
    }

    pub fn for_mysql(executor: &MySqlExecutor) -> ModuleDefinition {
        Self::for_root(SqlxMySqlConnector::from_sqlx_mysql_pool(
            executor.pool().clone(),
        ))
    }
}
