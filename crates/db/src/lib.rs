use sea_orm::{Database, DatabaseConnection, DbErr};

pub mod entity;
pub mod error;

fn make_db_url() -> String {
    let name = std::env::var("DATABASE_NAME").unwrap();
    let user = std::env::var("DATABASE_USER").unwrap();
    let password = std::env::var("DATABASE_PASS").unwrap();
    let port = std::env::var("DATABASE_PORT").unwrap();

    format!(
        "postgres://{}:{}@127.0.0.1:{}/{}",
        user, password, port, name
    )
}

pub async fn connect() -> Result<DatabaseConnection, DbErr> {
    Database::connect(make_db_url()).await
}
