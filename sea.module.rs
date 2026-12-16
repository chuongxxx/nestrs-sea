use nest_core::{
    hooks::NativeLifecycle,
    injector::{
        instance_wrapper::{DependencySpec, InjectionToken, Instance, NativeConstructor, Provider},
        module::ProviderRegistration,
    },
    interfaces::module_definition_interface::{
        AsyncModuleOptions, ModuleDefinition, ModuleMetadata, NativeProvider,
    },
};
use nest_store_kit::{MySqlExecutor, PgExecutor};
use sea_orm::{DatabaseConnection, EntityTrait, SqlxMySqlConnector, SqlxPostgresConnector};
use std::{any::type_name, marker::PhantomData, sync::Arc};

#[derive(Default)]
pub struct SeaModule;

/// A typed SeaORM entity paired with the connection selected by Nest DI.
/// This is not a TypeORM repository or transaction manager.
pub struct Repository<E> {
    connection: Arc<DatabaseConnection>,
    entity: PhantomData<E>,
}

impl<E: EntityTrait> Repository<E> {
    pub fn connection(&self) -> &DatabaseConnection {
        &self.connection
    }

    pub fn find(&self) -> sea_orm::Select<E> {
        E::find()
    }
}

pub fn get_data_source_token(name: Option<&str>) -> InjectionToken {
    match name {
        None | Some("default") => InjectionToken::of::<DatabaseConnection>(),
        Some(name) => InjectionToken::named(format!("SeaModule:data-source:{name}")),
    }
}

pub fn get_repository_token<E: EntityTrait>(name: Option<&str>) -> InjectionToken {
    match name {
        None | Some("default") => InjectionToken::of::<Repository<E>>(),
        Some(name) => InjectionToken::named(format!(
            "SeaModule:repository:{name:?}:{}",
            type_name::<E>()
        )),
    }
}

/// Used by Nest Core's `#[InjectRepository(Entity[, name])]` attribute.
#[allow(non_snake_case)]
pub fn getRepositoryToken<E: EntityTrait>(name: Option<&str>) -> InjectionToken {
    get_repository_token::<E>(name)
}

struct OwnedPool(Arc<DatabaseConnection>);

fn factory(
    token: InjectionToken,
    label: &str,
    dependency: InjectionToken,
    build: impl Fn(Arc<DatabaseConnection>) -> Instance + Send + Sync + 'static,
) -> NativeProvider {
    NativeProvider::new(ProviderRegistration::custom(
        token,
        label,
        Provider::Factory {
            inject: vec![dependency.clone()],
        },
    ))
    .with_constructor(NativeConstructor::sync(
        vec![DependencySpec::required(dependency)],
        move |args| {
            let connection = args
                .into_iter()
                .next()
                .flatten()
                .ok_or("missing Sea data source")?
                .downcast::<DatabaseConnection>()
                .map_err(|_| "Sea data source provider has the wrong type")?;
            Ok(build(connection))
        },
    ))
}

impl SeaModule {
    /// Backwards-compatible registration for a connection the caller owns.
    pub fn for_root(connection: DatabaseConnection) -> ModuleDefinition {
        Self::for_root_named(None, connection)
    }

    /// A caller-owned connection: Nest does not close it on application shutdown.
    pub fn for_root_named(name: Option<&str>, connection: DatabaseConnection) -> ModuleDefinition {
        let token = get_data_source_token(name);
        let mut module = ModuleMetadata::new::<Self>("SeaModule");
        // Named registration is new; make it visible to independent feature imports.
        // Keep the original for_root visibility contract for existing consumers.
        module.global = name.is_some_and(|name| name != "default");
        module.providers.push(NativeProvider::value(
            token.clone(),
            "DatabaseConnection",
            Arc::new(connection),
        ));
        module.exports.push(token);
        ModuleDefinition::dynamic_module(module)
    }

    /// Execute the Core async options factory after its imported dependencies
    /// resolve. The returned pool is owned by the app. Supply a dedicated pool,
    /// not a clone that another application still needs to use.
    pub fn for_root_async(options: AsyncModuleOptions<DatabaseConnection>) -> ModuleDefinition {
        Self::for_root_async_named(None, options)
    }

    pub fn for_root_async_named(
        name: Option<&str>,
        options: AsyncModuleOptions<DatabaseConnection>,
    ) -> ModuleDefinition {
        let token = get_data_source_token(name);
        let shutdown = factory(
            InjectionToken::named(format!("SeaModule:shutdown:{}", name.unwrap_or("default"))),
            "SeaPoolShutdown",
            token.clone(),
            |connection| Arc::new(OwnedPool(connection)),
        )
        .with_lifecycle(NativeLifecycle {
            onApplicationShutdown: Some(Arc::new(|instance, _| {
                Box::pin(async move {
                    let pool = instance
                        .downcast::<OwnedPool>()
                        .map_err(|_| "incorrect Sea pool shutdown provider")?;
                    pool.0
                        .close_by_ref()
                        .await
                        .map_err(|error| error.to_string())
                })
            })),
            ..Default::default()
        });
        let mut module = ModuleMetadata::new::<Self>("SeaModule");
        module.global = true;
        module.providers.push(shutdown);
        module.exports.push(token.clone());
        module.registerAsync(token, options)
    }

    /// Register an entity repository for a source exported by a root module.
    pub fn for_feature<E: EntityTrait>(name: Option<&str>) -> ModuleDefinition {
        let token = get_repository_token::<E>(name);
        let mut module = ModuleMetadata::new::<Self>("SeaFeatureModule");
        module.providers.push(factory(
            token.clone(),
            type_name::<Repository<E>>(),
            get_data_source_token(name),
            |connection| {
                Arc::new(Repository::<E> {
                    connection,
                    entity: PhantomData,
                })
            },
        ));
        module.exports.push(token);
        ModuleDefinition::dynamic_module(module)
    }

    #[allow(non_snake_case)]
    pub fn forRootAsync(options: AsyncModuleOptions<DatabaseConnection>) -> ModuleDefinition {
        Self::for_root_async(options)
    }

    #[allow(non_snake_case)]
    pub fn forFeature<E: EntityTrait>(name: Option<&str>) -> ModuleDefinition {
        Self::for_feature::<E>(name)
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
