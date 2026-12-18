use better_auth::AuthSchema;
use entity::{accounts, jwks, rate_limits, sessions, users, verifications};

pub type AppPluginSchema = better_auth::seaorm::PluginModels<
    <better_auth::seaorm::PluginModels as better_auth::seaorm::SeaOrmPluginSchema>::ApiKey,
    <better_auth::seaorm::PluginModels as better_auth::seaorm::SeaOrmPluginSchema>::DeviceCode,
    <better_auth::seaorm::PluginModels as better_auth::seaorm::SeaOrmPluginSchema>::Passkey,
    <better_auth::seaorm::PluginModels as better_auth::seaorm::SeaOrmPluginSchema>::TwoFactor,
    jwks::Model,
    <better_auth::seaorm::PluginModels as better_auth::seaorm::SeaOrmPluginSchema>::WalletAddress,
    rate_limits::Model,
>;

pub struct AppAuthSchema;

impl AuthSchema for AppAuthSchema {
    type User = users::Model;
    type Session = sessions::Model;
    type Account = accounts::Model;
    type Verification = verifications::Model;
    fn model_declarations() -> &'static [better_auth::schema::ModelDeclaration] {
        &[
            better_auth::schema::ModelDeclaration {
                role: better_auth::schema::EntityRole::User,
                model_name: Some("users"),
                fields: Some(&[
                    ("banExpires", "ban_expires"),
                    ("banReason", "ban_reason"),
                    ("createdAt", "created_at"),
                    ("displayUsername", "display_username"),
                    ("emailVerified", "email_verified"),
                    ("isAnonymous", "is_anonymous"),
                    ("updatedAt", "updated_at"),
                ]),
            },
            better_auth::schema::ModelDeclaration {
                role: better_auth::schema::EntityRole::Session,
                model_name: Some("sessions"),
                fields: Some(&[
                    ("createdAt", "created_at"),
                    ("expiresAt", "expires_at"),
                    ("impersonatedBy", "impersonated_by"),
                    ("ipAddress", "ip_address"),
                    ("updatedAt", "updated_at"),
                    ("userAgent", "user_agent"),
                    ("userId", "user_id"),
                ]),
            },
            better_auth::schema::ModelDeclaration {
                role: better_auth::schema::EntityRole::Account,
                model_name: Some("accounts"),
                fields: Some(&[
                    ("accessToken", "access_token"),
                    ("accessTokenExpiresAt", "access_token_expires_at"),
                    ("accountId", "account_id"),
                    ("createdAt", "created_at"),
                    ("idToken", "id_token"),
                    ("providerId", "provider_id"),
                    ("refreshToken", "refresh_token"),
                    ("refreshTokenExpiresAt", "refresh_token_expires_at"),
                    ("updatedAt", "updated_at"),
                    ("userId", "user_id"),
                ]),
            },
            better_auth::schema::ModelDeclaration {
                role: better_auth::schema::EntityRole::Verification,
                model_name: Some("verifications"),
                fields: Some(&[
                    ("createdAt", "created_at"),
                    ("expiresAt", "expires_at"),
                    ("updatedAt", "updated_at"),
                ]),
            },
        ]
    }
}
