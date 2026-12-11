//! Source: `typeorm-upstream/lib/interfaces/typeorm-options.interface.ts`.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use sea_orm::{ConnectOptions, DatabaseConnection};

use crate::data_sources::sea_core_module::SeaProvider;

pub type SeaDataSourceFactory = Arc<
    dyn Fn(
            ConnectOptions,
        )
            -> Pin<Box<dyn Future<Output = Result<DatabaseConnection, sea_orm::DbErr>> + Send>>
        + Send
        + Sync,
>;

pub type SeaRetryPredicate = Arc<dyn Fn(&sea_orm::DbErr) -> bool + Send + Sync>;

pub trait SeaOptionsFactory: Send + Sync {
    fn create_sea_options(
        &self,
        connection_name: Option<&str>,
    ) -> Pin<Box<dyn Future<Output = SeaModuleOptions> + Send + '_>>;
}

#[derive(Clone)]
pub struct SeaModuleOptions {
    pub name: Option<String>,
    pub url: Option<String>,
    pub connect_options: Option<ConnectOptions>,
    pub retry_attempts: usize,
    pub retry_delay_ms: u64,
    pub auto_load_entities: bool,
    pub verbose_retry_log: bool,
    pub manual_initialization: bool,
    pub to_retry: Option<SeaRetryPredicate>,
}

impl Default for SeaModuleOptions {
    fn default() -> Self {
        Self {
            name: None,
            url: None,
            connect_options: None,
            retry_attempts: 9,
            retry_delay_ms: 3000,
            auto_load_entities: false,
            verbose_retry_log: false,
            manual_initialization: false,
            to_retry: None,
        }
    }
}

impl SeaModuleOptions {
    pub fn named(name: impl Into<String>) -> Self {
        Self {
            name: Some(name.into()),
            ..Self::default()
        }
    }

    pub fn with_url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    pub fn with_connect_options(mut self, connect_options: ConnectOptions) -> Self {
        self.connect_options = Some(connect_options);
        self
    }
}

#[derive(Clone, Default)]
pub struct SeaModuleAsyncOptions {
    pub name: Option<String>,
    pub imports: Vec<String>,
    pub use_existing: Option<String>,
    pub use_class: Option<String>,
    pub use_factory: Option<Arc<dyn Fn() -> SeaModuleOptions + Send + Sync>>,
    pub data_source_factory: Option<SeaDataSourceFactory>,
    pub inject: Vec<String>,
    pub extra_providers: Vec<SeaProvider>,
}
