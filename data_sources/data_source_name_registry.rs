//! Source: `typeorm-upstream/lib/data-source-name.registry.ts`.

use std::collections::HashSet;
use std::sync::Mutex;

use once_cell::sync::Lazy;

use crate::data_sources::exceptions::{DuplicateDataSourceException, SeaResult};

static REGISTERED_NAMES: Lazy<Mutex<HashSet<String>>> = Lazy::new(|| Mutex::new(HashSet::new()));

pub struct DataSourceNameRegistry;

impl DataSourceNameRegistry {
    pub fn register(data_source_name: impl Into<String>) -> SeaResult<()> {
        let data_source_name = data_source_name.into();
        let mut registered_names = REGISTERED_NAMES
            .lock()
            .expect("data source name registry lock");
        if registered_names.contains(&data_source_name) {
            return Err(DuplicateDataSourceException::new(data_source_name).into());
        }
        registered_names.insert(data_source_name);
        Ok(())
    }

    pub fn unregister(data_source_name: impl AsRef<str>) {
        REGISTERED_NAMES
            .lock()
            .expect("data source name registry lock")
            .remove(data_source_name.as_ref());
    }

    pub fn has(data_source_name: impl AsRef<str>) -> bool {
        REGISTERED_NAMES
            .lock()
            .expect("data source name registry lock")
            .contains(data_source_name.as_ref())
    }

    pub fn clear() {
        REGISTERED_NAMES
            .lock()
            .expect("data source name registry lock")
            .clear();
    }
}
