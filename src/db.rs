use sea_orm::{Database, DatabaseConnection, DbErr};

fn make_db_url() -> String {
    let name = std::env::var("DATABASE_NAME").expect("DATABASE_NAME is not set");
    let user = std::env::var("DATABASE_USER").expect("DATABASE_USER is not set");
    let host = std::env::var("DATABASE_HOST").unwrap_or_else(|_| "127.0.0.1".to_owned());
    let password = std::env::var("DATABASE_PASS").expect("DATABASE_PASS is not set");
    let port = std::env::var("DATABASE_PORT").expect("DATABASE_PORT is not set");

    format!(
        "postgres://{}:{}@{}:{}/{}",
        user, password, host, port, name
    )
}

pub async fn connect() -> Result<DatabaseConnection, DbErr> {
    Database::connect(make_db_url()).await
}
