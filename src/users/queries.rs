use sea_orm::{DatabaseConnection, DbErr, EntityTrait};
use uuid::Uuid;

use entity::{prelude::Users, users};

pub async fn find_by_id(db: &DatabaseConnection, id: Uuid) -> Result<Option<users::Model>, DbErr> {
    Users::find_by_id(id).one(db).await
}
