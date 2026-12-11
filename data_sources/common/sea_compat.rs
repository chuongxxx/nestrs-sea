//! Source: `typeorm-upstream/lib/common/typeorm-compat.ts`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Connection;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AbstractRepository;

pub fn resolve_sea_export(export_name: &str) -> Option<&'static str> {
    match export_name {
        "Connection" => Some("Connection"),
        "AbstractRepository" => Some("AbstractRepository"),
        _ => None,
    }
}
