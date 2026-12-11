pub mod circular_dependency_exception;
pub mod duplicate_data_source_exception;

pub use circular_dependency_exception::CircularDependencyException;
pub use duplicate_data_source_exception::DuplicateDataSourceException;

#[derive(Debug, thiserror::Error)]
pub enum SeaError {
    #[error(transparent)]
    CircularDependency(#[from] CircularDependencyException),
    #[error(transparent)]
    DuplicateDataSource(#[from] DuplicateDataSourceException),
    #[error("SeaORM data source error: {0}")]
    DataSource(#[from] sea_orm::DbErr),
    #[error("{0}")]
    Message(String),
}

pub type SeaResult<T> = Result<T, SeaError>;
