use sea_orm_migration::{prelude::*, sea_orm::Schema};

use crate::helper::load_entities;

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261031_161545_create_tables_from_schema"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let schema = Schema::new(manager.get_database_backend());

        // Order matters: a table must come after every table it references.
        let entities = load_entities(&schema);

        for ddl in entities {
            ddl.apply(manager).await?;
        }

        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let schema = Schema::new(manager.get_database_backend());

        let mut entities = load_entities(&schema);
        entities.reverse();
        let entities = entities;

        for ddl in entities {
            ddl.drop(manager).await?;
        }

        Ok(())
    }
}
