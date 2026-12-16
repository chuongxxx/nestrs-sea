# nestrs-sea

SeaORM connection and typed repository providers for NestRS.

## Native module

Import `SeaModule::forRootAsync` for the default source. The Core async
descriptor resolves its imported Nest providers before calling the factory.
Import `SeaModule::forFeature::<Entity>(None)` in the module that owns the
repository consumer.

```rust,ignore
use nest_core::{Injectable, Module};
use nest_sea::{Repository, SeaModule, sea_orm::{Database, DatabaseConnection}};
use std::sync::Arc;

#[Module(imports = [
    SeaModule::forRootAsync({
        imports: [ConfigModule],
        inject: [DatabaseConfig],
        useFactory: async move |config: Arc<DatabaseConfig>| -> Result<DatabaseConnection, String> {
            Database::connect(config.url()).await.map_err(|error| error.to_string())
        },
    }),
    SeaModule::forFeature::<widget::Entity>(None),
], providers = [WidgetService])]
#[derive(Default)]
struct WidgetModule;

struct WidgetService(Arc<Repository<widget::Entity>>);

#[Injectable]
impl WidgetService {
    fn new(#[InjectRepository(widget::Entity)] repository: Arc<Repository<widget::Entity>>) -> Self {
        Self(repository)
    }
}
```

For a named connection, use `SeaModule::for_root_async_named` with Core's
`AsyncModuleOptions<DatabaseConnection>`, register the corresponding
`SeaModule::for_feature::<Entity>(Some(name))`, and inject with
`#[InjectRepository(Entity, name)]`. Named and default tokens do not
fall back to one another. For a direct named connection injection use
`#[Inject(token = nest_sea::get_data_source_token(Some(name)))]`.

The async factory is responsible for creating or providing a connection.
The app closes this **owned** pool on shutdown. Do not give the async
factory a pool another application still needs. The older synchronous
`SeaModule::for_root(DatabaseConnection)` remains caller-owned and
keeps its original visibility. The module does not create, synchronize,
or migrate schemas. A repository is the typed SeaORM entity paired with
the injected connection; it is not a TypeORM repository implementation.
Legacy token and module descriptors are still available under `data_sources`.

## Verification

`cargo test --locked --all-targets` exercises native DI against in-memory
SQLite. PostgreSQL verification is opt-in: create a throwaway loopback
database named `nestrs_sea_test` with user `nestrs_test`, set
`NESTRS_SEA_POSTGRES_URL` to that database, then run
`cargo test --locked --test postgres_integration -- --ignored`. The test
refuses any other host, database, or username and operates in one
freshly generated schema.
