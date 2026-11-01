#[derive(Debug, thiserror::Error)]
#[error("database error")]
pub struct DbError(#[from] sea_orm::DbErr);
