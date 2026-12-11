//! Source: `typeorm-upstream/lib/common/typeorm.utils.ts`.

use std::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use tokio::time::{Duration, sleep};

use crate::data_sources::common::sea_decorators::DataSourceTokenInput;
use crate::data_sources::exceptions::{CircularDependencyException, SeaError, SeaResult};
use crate::data_sources::interfaces::EntityClassOrSchema;
use crate::data_sources::sea_constants::{
    DATA_SOURCE_TOKEN, DEFAULT_DATA_SOURCE_NAME, ENTITY_MANAGER_TOKEN,
};

static UNIQUE_COUNTER: AtomicU64 = AtomicU64::new(0);

pub fn get_repository_token(
    entity: Option<&EntityClassOrSchema>,
    data_source: DataSourceTokenInput<'_>,
) -> SeaResult<String> {
    let entity =
        entity.ok_or_else(|| CircularDependencyException::new(Some("@InjectRepository()")))?;
    let data_source_prefix = get_data_source_prefix(data_source);
    if let Some(custom_repository_name) = entity.custom_repository_name() {
        return Ok(if data_source_prefix.is_empty() {
            custom_repository_name.to_string()
        } else {
            format!("{data_source_prefix}{custom_repository_name}")
        });
    }
    Ok(format!("{data_source_prefix}{}", entity.repository_name()))
}

pub fn get_custom_repository_token(repository: Option<&EntityClassOrSchema>) -> SeaResult<String> {
    repository
        .map(|repository| repository.name().to_string())
        .ok_or_else(|| CircularDependencyException::new(Some("@InjectRepository()")).into())
}

pub fn get_data_source_token(data_source: DataSourceTokenInput<'_>) -> String {
    match data_source {
        DataSourceTokenInput::Name(DEFAULT_DATA_SOURCE_NAME) => DATA_SOURCE_TOKEN.to_string(),
        DataSourceTokenInput::Name(name) => format!("{name}DataSource"),
        DataSourceTokenInput::Options(options) => match options.name.as_deref() {
            None | Some(DEFAULT_DATA_SOURCE_NAME) => DATA_SOURCE_TOKEN.to_string(),
            Some(name) => format!("{name}DataSource"),
        },
    }
}

pub fn get_connection_token(data_source: DataSourceTokenInput<'_>) -> String {
    get_data_source_token(data_source)
}

pub fn get_data_source_prefix(data_source: DataSourceTokenInput<'_>) -> String {
    match data_source {
        DataSourceTokenInput::Name(DEFAULT_DATA_SOURCE_NAME) => String::new(),
        DataSourceTokenInput::Name(name) => format!("{name}_"),
        DataSourceTokenInput::Options(options) => match options.name.as_deref() {
            None | Some(DEFAULT_DATA_SOURCE_NAME) => String::new(),
            Some(name) => format!("{name}_"),
        },
    }
}

pub fn get_entity_manager_token(data_source: DataSourceTokenInput<'_>) -> String {
    match data_source {
        DataSourceTokenInput::Name(DEFAULT_DATA_SOURCE_NAME) => ENTITY_MANAGER_TOKEN.to_string(),
        DataSourceTokenInput::Name(name) => format!("{name}EntityManager"),
        DataSourceTokenInput::Options(options) => match options.name.as_deref() {
            None | Some(DEFAULT_DATA_SOURCE_NAME) => ENTITY_MANAGER_TOKEN.to_string(),
            Some(name) => format!("{name}EntityManager"),
        },
    }
}

pub async fn handle_retry<T, Fut, Factory, ShouldRetry>(
    retry_attempts: usize,
    retry_delay_ms: u64,
    data_source_name: &str,
    verbose_retry_log: bool,
    mut factory: Factory,
    to_retry: Option<ShouldRetry>,
) -> SeaResult<T>
where
    Fut: Future<Output = SeaResult<T>>,
    Factory: FnMut() -> Fut,
    ShouldRetry: Fn(&SeaError) -> bool,
{
    let attempts = retry_attempts.max(1);
    let mut error_count = 0;
    loop {
        match factory().await {
            Ok(value) => return Ok(value),
            Err(error) => {
                if to_retry.as_ref().is_some_and(|to_retry| !to_retry(&error)) {
                    return Err(error);
                }
                error_count += 1;
                let data_source_info = if data_source_name == DEFAULT_DATA_SOURCE_NAME {
                    String::new()
                } else {
                    format!(" ({data_source_name})")
                };
                let verbose_message = if verbose_retry_log {
                    format!(" Message: {error}.")
                } else {
                    String::new()
                };
                eprintln!(
                    "Unable to connect to the database{data_source_info}.{verbose_message} Retrying ({error_count})..."
                );
                if error_count >= attempts {
                    return Err(error);
                }
                sleep(Duration::from_millis(retry_delay_ms)).await;
            }
        }
    }
}

pub fn get_data_source_name(name: &Option<String>) -> String {
    name.clone()
        .unwrap_or_else(|| DEFAULT_DATA_SOURCE_NAME.to_string())
}

pub fn generate_string() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or_default();
    let counter = UNIQUE_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("{nanos:x}-{counter:x}")
}
