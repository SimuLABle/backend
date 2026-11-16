use entity::*;
use sea_orm_migration::{
    prelude::*,
    sea_orm::{Schema, TransactionTrait},
};

pub struct Migration;

impl MigrationName for Migration {
    fn name(&self) -> &str {
        "m20261031_161545_create_tables_from_schema"
    }
}

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let backend = manager.get_database_backend();
        let schema = Schema::new(backend);

        let transaction = manager.get_connection().begin().await?;
        let transaction_manager = SchemaManager::new(&transaction);

        for mut stmt in [
            // Users
            schema.create_table_from_entity(users::Entity),
            // Auth
            schema.create_table_from_entity(sessions::Entity),
            schema.create_table_from_entity(accounts::Entity),
            schema.create_table_from_entity(verifications::Entity),
            schema.create_table_from_entity(jwks::Entity),
            // Security
            schema.create_table_from_entity(rate_limits::Entity),
            // Scripting
            schema.create_table_from_entity(blobs::Entity),
            schema.create_table_from_entity(workspace_kinds::Entity),
            schema.create_table_from_entity(workspaces::Entity),
            schema.create_table_from_entity(workspace_versions::Entity),
            schema.create_table_from_entity(workspace_file_roles::Entity),
            schema.create_table_from_entity(workspace_kind_roles::Entity),
            schema.create_table_from_entity(workspace_version_files::Entity),
            // Simulation Building
            schema.create_table_from_entity(environments::Entity),
            schema.create_table_from_entity(challenges::Entity),
            // User Space
            schema.create_table_from_entity(user_scripts::Entity),
            schema.create_table_from_entity(execution_status::Entity),
            schema.create_table_from_entity(executions::Entity),
            schema.create_table_from_entity(sandboxes::Entity),
            schema.create_table_from_entity(runs::Entity),
            // Logs
            schema.create_table_from_entity(audit_actions::Entity),
            schema.create_table_from_entity(audit_resource_types::Entity),
            schema.create_table_from_entity(audit_logs::Entity),
        ] {
            let TableRef::Table(TableName(_, table), _) = stmt.get_table_name().unwrap() else {
                unreachable!()
            };

            let table_name = table.to_string();

            println!("Creating table '{}'", table_name);

            let status = transaction_manager
                .create_table(stmt.if_not_exists().to_owned())
                .await;
            if let Err(err) = status {
                transaction.rollback().await?;
                panic!("{}", err)
            }

            println!("Table '{}' has been created", table_name);
        }

        transaction.commit().await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let transaction = manager.get_connection().begin().await?;
        let transaction_manager = SchemaManager::new(&transaction);

        for table in [
            // Logs
            "audit_logs",
            "audit_resource_types",
            "audit_actions",
            // User Space
            "runs",
            "sandboxes",
            "executions",
            "execution_status",
            "user_scripts",
            // Simulation Building
            "challenges",
            "environments",
            // Scripting
            "workspace_version_files",
            "workspace_kind_roles",
            "workspace_file_roles",
            "workspace_versions",
            "workspaces",
            "workspace_kinds",
            "blobs",
            // Security
            "rate_limits",
            // Auth
            "jwks",
            "verifications",
            "accounts",
            "sessions",
            // Users
            "users",
        ] {
            let status = transaction_manager
                .drop_table(Table::drop().if_exists().table(table).to_owned())
                .await;
            if let Err(err) = status {
                transaction.rollback().await?;
                panic!("{}", err)
            }
        }

        transaction.commit().await
    }
}
