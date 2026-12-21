pub use sea_orm_migration::prelude::*;

pub(crate) mod helper;

mod m20261031_161545_create_tables_from_schema;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![Box::new(
            m20261031_161545_create_tables_from_schema::Migration,
        )]
    }
}
