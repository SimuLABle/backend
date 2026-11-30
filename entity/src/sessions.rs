use better_auth::seaorm::AuthEntity;
use sea_orm::{entity::prelude::*, sea_query::PgFunc};

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, DeriveEntityModel, AuthEntity)]
#[auth(role = "session", row_presence)]
#[sea_orm(table_name = "sessions")]
pub struct Model {
    #[sea_orm(
        primary_key,
        auto_increment = false,
        default_expr = "PgFunc::gen_random_uuid()"
    )]
    pub id: Uuid,
    #[auth(alias = "expiresAt")]
    pub expires_at: DateTimeUtc,
    #[sea_orm(unique)]
    pub token: String,
    #[auth(alias = "createdAt")]
    pub created_at: DateTimeUtc,
    #[auth(alias = "updatedAt")]
    pub updated_at: DateTimeUtc,
    #[auth(alias = "ipAddress")]
    pub ip_address: Option<String>,
    #[auth(alias = "userAgent")]
    pub user_agent: Option<String>,
    #[auth(alias = "userId")]
    pub user_id: Uuid,
    #[auth(alias = "impersonatedBy")]
    pub impersonated_by: Option<String>,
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
