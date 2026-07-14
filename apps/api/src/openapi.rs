use crate::routes::{Health, LoginRequest, UserResponse};
use utoipa::{
    openapi::security::{ApiKey, ApiKeyValue, SecurityScheme},
    Modify, OpenApi as DeriveOpenApi,
};
pub struct SecurityAddon;
impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "cookieAuth",
                SecurityScheme::ApiKey(ApiKey::Cookie(ApiKeyValue::new("access_token"))),
            );
        }
    }
}
#[derive(DeriveOpenApi)]
#[openapi(
    paths(
        crate::routes::health,
        crate::routes::login_handler,
        crate::routes::refresh_handler,
        crate::routes::logout_handler,
        crate::routes::me_handler,
        crate::routes::profile_handler
    ),
    components(schemas(Health, LoginRequest, UserResponse)),
    modifiers(&SecurityAddon)
)]
pub struct ApiDoc;
