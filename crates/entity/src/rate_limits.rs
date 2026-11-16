use better_auth::seaorm::AuthEntity;
use sea_orm::{entity::prelude::*, sea_query::PgFunc};

#[derive(Clone, Debug, serde::Serialize, DeriveEntityModel, AuthEntity)]
#[auth(role = "rate_limit", model_name = "rate_limits")]
#[sea_orm(table_name = "rate_limits")]
pub struct Model {
    #[sea_orm(
        primary_key,
        auto_increment = false,
        default_expr = "PgFunc::gen_random_uuid()"
    )]
    pub id: Uuid,
    #[sea_orm(unique)]
    pub key: String,
    #[sea_orm(column_type = "Integer")]
    pub count: better_auth::seaorm::SqlNumber,
    #[auth(alias = "lastRequest")]
    pub last_request: i64,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
