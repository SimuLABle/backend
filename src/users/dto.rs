use sea_orm::prelude::DateTimeUtc;
use serde::Serialize;
use uuid::Uuid;

use entity::users;

#[derive(Serialize)]
pub struct UserResponse {
    pub id: Uuid,

    pub username: Option<String>,
    pub display_username: Option<String>,

    pub image: String,

    pub created_at: DateTimeUtc,
    pub updated_at: DateTimeUtc,
    pub deleted_at: Option<DateTimeUtc>,
}

impl From<users::Model> for UserResponse {
    fn from(m: users::Model) -> Self {
        Self {
            id: m.id,

            username: m.username,
            display_username: m.display_username,

            image: m.image,

            created_at: m.created_at,
            updated_at: m.updated_at,
            deleted_at: m.deleted_at,
        }
    }
}
