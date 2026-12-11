//! Source: `typeorm-upstream/lib/interfaces/entity-class-or-schema.type.ts`.

use std::any::{TypeId, type_name};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EntityClassOrSchema {
    EntityClass {
        type_id: TypeId,
        name: String,
        is_custom_repository: bool,
    },
    EntitySchema {
        name: String,
        target_name: Option<String>,
    },
}

impl EntityClassOrSchema {
    pub fn of<T: 'static>() -> Self {
        Self::EntityClass {
            type_id: TypeId::of::<T>(),
            name: short_type_name(type_name::<T>()).to_string(),
            is_custom_repository: false,
        }
    }

    pub fn repository<T: 'static>() -> Self {
        Self::EntityClass {
            type_id: TypeId::of::<T>(),
            name: short_type_name(type_name::<T>()).to_string(),
            is_custom_repository: true,
        }
    }

    pub fn named(name: impl Into<String>) -> Self {
        Self::EntityClass {
            type_id: TypeId::of::<()>(),
            name: name.into(),
            is_custom_repository: false,
        }
    }

    pub fn schema(name: impl Into<String>) -> Self {
        Self::EntitySchema {
            name: name.into(),
            target_name: None,
        }
    }

    pub fn schema_with_target(name: impl Into<String>, target_name: impl Into<String>) -> Self {
        Self::EntitySchema {
            name: name.into(),
            target_name: Some(target_name.into()),
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Self::EntityClass { name, .. } | Self::EntitySchema { name, .. } => name,
        }
    }

    pub fn repository_name(&self) -> String {
        match self {
            Self::EntitySchema { name, target_name } => {
                format!("{}Repository", target_name.as_deref().unwrap_or(name))
            }
            Self::EntityClass { name, .. } => format!("{name}Repository"),
        }
    }

    pub fn custom_repository_name(&self) -> Option<&str> {
        match self {
            Self::EntityClass {
                name,
                is_custom_repository: true,
                ..
            } => Some(name),
            _ => None,
        }
    }
}

fn short_type_name(name: &str) -> &str {
    name.rsplit("::").next().unwrap_or(name)
}
