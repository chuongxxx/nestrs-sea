use sea_orm::{ConnectionTrait, DatabaseBackend, DatabaseConnection, DbErr, Statement};

pub async fn ensure_base_entity_columns(
    database: &DatabaseConnection,
    tables: impl IntoIterator<Item = impl AsRef<str>>,
) -> Result<(), DbErr> {
    for table in tables {
        let table = table.as_ref();
        execute(database, add_uuid_extension()).await?;
        execute(
            database,
            add_column(table, "created_at", "timestamptz NOT NULL DEFAULT now()"),
        )
        .await?;
        execute(
            database,
            add_column(table, "updated_at", "timestamptz NOT NULL DEFAULT now()"),
        )
        .await?;
        execute(database, add_column(table, "deleted_at", "timestamptz")).await?;
        execute(database, add_column(table, "created_by", "uuid")).await?;
        execute(database, add_column(table, "updated_by", "uuid")).await?;
        execute(database, add_column(table, "deleted_by", "uuid")).await?;
        execute(database, add_column(table, "performed_by", "uuid")).await?;
    }
    Ok(())
}

async fn execute(database: &DatabaseConnection, sql: String) -> Result<(), DbErr> {
    database
        .execute(Statement::from_string(DatabaseBackend::Postgres, sql))
        .await
        .map(|_| ())
}

fn add_uuid_extension() -> String {
    r#"CREATE EXTENSION IF NOT EXISTS "uuid-ossp""#.to_string()
}

fn add_column(table: &str, column: &str, definition: &str) -> String {
    format!(
        r#"ALTER TABLE IF EXISTS "{}" ADD COLUMN IF NOT EXISTS "{}" {}"#,
        escape_ident(table),
        escape_ident(column),
        definition,
    )
}

fn escape_ident(value: &str) -> String {
    value.replace('"', "\"\"")
}
