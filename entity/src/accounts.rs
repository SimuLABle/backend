use better_auth::seaorm::AuthEntity;
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, DeriveEntityModel, AuthEntity)]
#[auth(role = "account")]
#[sea_orm(table_name = "accounts")]
pub struct Model {
    #[sea_orm(
        primary_key,
        auto_increment = false,
        default_expr = r#"Expr::cust("uuidv7()")"#
    )]
    pub id: Uuid,
    #[auth(alias = "accountId")]
    pub account_id: String,
    #[auth(alias = "providerId")]
    pub provider_id: String,
    #[auth(alias = "userId")]
    pub user_id: Uuid,
    #[auth(alias = "accessToken")]
    pub access_token: Option<String>,
    #[auth(alias = "refreshToken")]
    pub refresh_token: Option<String>,
    #[auth(alias = "idToken")]
    pub id_token: Option<String>,
    #[auth(alias = "accessTokenExpiresAt")]
    pub access_token_expires_at: Option<DateTimeUtc>,
    #[auth(alias = "refreshTokenExpiresAt")]
    pub refresh_token_expires_at: Option<DateTimeUtc>,
    pub scope: Option<String>,
    pub password: Option<String>,
    #[auth(alias = "createdAt")]
    pub created_at: DateTimeUtc,
    #[auth(alias = "updatedAt")]
    pub updated_at: DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::users::Entity",
        from = "Column::UserId",
        to = "super::users::Column::Id",
        on_update = "NoAction",
        on_delete = "Cascade"
    )]
    Users,
}

impl Related<super::users::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Users.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
