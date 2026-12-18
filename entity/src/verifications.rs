use better_auth::seaorm::AuthEntity;
use sea_orm::{entity::prelude::*, sea_query::PgFunc};

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, DeriveEntityModel, AuthEntity)]
#[auth(role = "verification")]
#[sea_orm(table_name = "verifications")]
pub struct Model {
    #[sea_orm(
        primary_key,
        auto_increment = false,
        default_expr = "PgFunc::gen_random_uuid()"
    )]
    pub id: Uuid,
    pub identifier: String,
    pub value: String,
    #[auth(alias = "expiresAt")]
    pub expires_at: DateTimeUtc,
    #[auth(alias = "createdAt")]
    pub created_at: DateTimeUtc,
    #[auth(alias = "updatedAt")]
    pub updated_at: DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
