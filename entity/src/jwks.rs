use better_auth::seaorm::AuthEntity;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, DeriveEntityModel, AuthEntity)]
#[auth(role = "jwk")]
#[sea_orm(table_name = "jwks")]
pub struct Model {
    #[sea_orm(
        primary_key,
        auto_increment = false,
        default_expr = r#"Expr::cust("uuidv7()")"#
    )]
    pub id: Uuid,
    #[auth(alias = "publicKey")]
    pub public_key: String,
    #[auth(alias = "privateKey")]
    pub private_key: String,
    #[auth(alias = "createdAt")]
    pub created_at: DateTimeUtc,
    #[auth(alias = "expiresAt")]
    pub expires_at: Option<DateTimeUtc>,
    pub alg: Option<String>,
    pub crv: Option<String>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
