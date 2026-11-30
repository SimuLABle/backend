use better_auth::seaorm::AuthEntity;
use sea_orm::{entity::prelude::*, sea_query::PgFunc};

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, DeriveEntityModel, AuthEntity)]
#[auth(role = "user")]
#[sea_orm(table_name = "users")]
pub struct Model {
    #[sea_orm(
        primary_key,
        auto_increment = false,
        default_expr = "PgFunc::gen_random_uuid()"
    )]
    pub id: Uuid,

    pub name: String,

    #[sea_orm(unique)]
    pub email: Option<String>,
    #[auth(alias = "emailVerified")]
    pub email_verified: bool,

    #[sea_orm(default_value = "00000000-0000-0000-0000-000000000000")]
    pub image: String,

    #[sea_orm(unique)]
    #[serde(rename = "username")]
    pub username: Option<String>,
    #[serde(rename = "display_username")]
    #[auth(alias = "displayUsername")]
    pub display_username: Option<String>,

    #[auth(alias = "isAnonymous")]
    pub is_anonymous: Option<bool>,

    pub role: Option<String>,

    pub banned: Option<bool>,
    #[auth(alias = "banReason")]
    pub ban_reason: Option<String>,
    #[auth(alias = "banExpires")]
    pub ban_expires: Option<DateTimeUtc>,

    #[auth(alias = "createdAt")]
    #[sea_orm(default_expr = "Expr::current_timestamp()")]
    pub created_at: DateTimeUtc,
    #[auth(alias = "updatedAt")]
    #[sea_orm(default_expr = "Expr::current_timestamp()")]
    pub updated_at: DateTimeUtc,
    pub deleted_at: Option<DateTimeUtc>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(has_many = "super::accounts::Entity")]
    Accounts,
    #[sea_orm(has_many = "super::audit_logs::Entity")]
    AuditLogs,
    #[sea_orm(has_many = "super::challenges::Entity")]
    Challenges,
    #[sea_orm(has_many = "super::environments::Entity")]
    Environments,
    #[sea_orm(has_many = "super::executions::Entity")]
    Executions,
    #[sea_orm(has_many = "super::sessions::Entity")]
    Sessions,
    #[sea_orm(has_many = "super::user_scripts::Entity")]
    UserScripts,
    #[sea_orm(has_many = "super::workspace_versions::Entity")]
    WorkspaceVersions,
}

impl Related<super::accounts::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Accounts.def()
    }
}

impl Related<super::audit_logs::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::AuditLogs.def()
    }
}

impl Related<super::challenges::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Challenges.def()
    }
}

impl Related<super::environments::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Environments.def()
    }
}

impl Related<super::executions::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Executions.def()
    }
}

impl Related<super::sessions::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::Sessions.def()
    }
}

impl Related<super::user_scripts::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::UserScripts.def()
    }
}

impl Related<super::workspace_versions::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::WorkspaceVersions.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}
