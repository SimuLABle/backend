use entity::*;
use sea_orm::{EntityTrait, Schema};
use sea_orm_migration::prelude::*;

/// Every DDL statement required to materialize one entity.
///
/// `Schema::create_table_from_entity` only emits column-level constraints.
/// Indexes declared with `indexed` and composite `unique_key` groups come
/// from `Schema::create_index_from_entity` and must be created right after
/// the table, before any table that references them through a foreign key.
pub struct EntityDdl {
    table_name: String,
    table: (TableCreateStatement, TableDropStatement),
    indexes: Vec<IndexCreateStatement>,
}

impl EntityDdl {
    pub fn new<E: EntityTrait>(schema: &Schema, entity: E) -> Self {
        let table_name = entity.table_name().to_owned();

        let create = schema
            .create_table_from_entity(entity)
            .if_not_exists()
            .to_owned();
        let drop = Table::drop()
            .if_exists()
            .table(table_name.clone())
            .to_owned();
        let indexes = schema.create_index_from_entity(entity);

        Self {
            table_name,
            table: (create, drop),
            indexes,
        }
    }

    pub async fn apply(self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {
        let backend = manager.get_database_backend();

        let name = &self.table_name;

        eprintln!("\n>>>>>>>>>>>>>>>\tcreating table '{name}'");
        eprintln!("{}", backend.build(&self.table.0));

        manager
            .create_table(self.table.0)
            .await
            .map_err(|err| DbErr::Migration(format!("cannot create table '{name}': {err}")))?;

        for index in self.indexes {
            eprintln!("{}", backend.build(&index));

            manager.create_index(index).await.map_err(|err| {
                DbErr::Migration(format!("cannot create index on '{name}': {err}"))
            })?;
        }

        eprintln!("<<<<<<<<<<<<<<<");

        Ok(())
    }

    pub async fn drop(self, manager: &SchemaManager<'_>) -> Result<(), DbErr> {
        let backend = manager.get_database_backend();

        eprintln!("\n\tcreating table '{}'", self.table_name);
        eprintln!(
            ">>>>>>>>>>>>>>>\n{}\n<<<<<<<<<<<<<<<",
            backend.build(&self.table.1)
        );

        manager.drop_table(self.table.1).await?;

        Ok(())
    }

    pub fn with_indexes(mut self, indexes: Vec<IndexCreateStatement>) -> Self {
        for index in indexes {
            self.indexes.push(index);
        }
        self
    }
}

pub fn load_entities(schema: &Schema) -> Vec<EntityDdl> {
    vec![
        // Users
        EntityDdl::new(schema, users::Entity),
        // Auth
        EntityDdl::new(schema, sessions::Entity),
        EntityDdl::new(schema, accounts::Entity),
        EntityDdl::new(schema, verifications::Entity),
        EntityDdl::new(schema, jwks::Entity),
        // Security
        EntityDdl::new(schema, rate_limits::Entity),
        // Scripting
        EntityDdl::new(schema, blobs::Entity),
        EntityDdl::new(schema, workspace_kinds::Entity),
        EntityDdl::new(schema, workspaces::Entity),
        EntityDdl::new(schema, workspace_versions::Entity).with_indexes(vec![
            Index::create()
                .name("workspace_versions_id_workspace_id_key")
                .table(workspace_versions::Entity)
                .col(workspace_versions::Column::Id)
                .col(workspace_versions::Column::WorkspaceId)
                .unique()
                .to_owned(),
            Index::create()
                .name("workspace_versions_workspace_id_tag")
                .table(workspace_versions::Entity)
                .col(workspace_versions::Column::WorkspaceId)
                .col(workspace_versions::Column::Tag)
                .unique()
                .to_owned(),
        ]),
        EntityDdl::new(schema, workspace_file_roles::Entity),
        EntityDdl::new(schema, workspace_kind_roles::Entity),
        EntityDdl::new(schema, workspace_version_files::Entity),
        // Simulation Building
        EntityDdl::new(schema, environments::Entity).with_indexes(vec![
            Index::create()
                .name("environments_id_workspace_id_key")
                .table(environments::Entity)
                .col(environments::Column::Id)
                .col(environments::Column::WorkspaceId)
                .unique()
                .to_owned(),
        ]),
        EntityDdl::new(schema, environment_versions::Entity).with_indexes(vec![
            Index::create()
                .name("environment_versions_workspace_version_id_environment_id_key")
                .table(environment_versions::Entity)
                .col(environment_versions::Column::WorkspaceVersionId)
                .col(environment_versions::Column::EnvironmentId)
                .unique()
                .to_owned(),
        ]),
        EntityDdl::new(schema, challenges::Entity).with_indexes(vec![
            Index::create()
                .name("challenges_id_workspace_id_key")
                .table(challenges::Entity)
                .col(challenges::Column::Id)
                .col(challenges::Column::WorkspaceId)
                .unique()
                .to_owned(),
            Index::create()
                .name("challenges_id_environment_id_key")
                .table(challenges::Entity)
                .col(challenges::Column::Id)
                .col(challenges::Column::EnvironmentId)
                .unique()
                .to_owned(),
        ]),
        EntityDdl::new(schema, challenge_versions::Entity),
        EntityDdl::new(schema, challenge_compatibility::Entity),
        // User Space
        EntityDdl::new(schema, user_scripts::Entity),
        EntityDdl::new(schema, execution_status::Entity),
        EntityDdl::new(schema, executions::Entity),
        EntityDdl::new(schema, sandboxes::Entity),
        EntityDdl::new(schema, runs::Entity),
        // Logs
        EntityDdl::new(schema, audit_actions::Entity),
        EntityDdl::new(schema, audit_resource_types::Entity),
        EntityDdl::new(schema, audit_logs::Entity),
    ]
}
