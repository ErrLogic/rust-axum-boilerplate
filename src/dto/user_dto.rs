use log::error;
use crate::entity::user::User;
use serde::{Deserialize, Serialize};
use time::format_description::well_known::Rfc3339;
use validator::Validate;
use uuid::Uuid;

#[derive(Clone, Serialize, Deserialize, Validate)]
pub struct UserLoginDto {
    #[validate(email(message = "Email is not valid"))]
    pub email: String,
    #[validate(length(
        min = 3,
        max = 20,
        message = "Password must be between 3 and 20 characters"
    ))]
    pub password: String,
}

#[derive(Clone, Serialize, Deserialize, Validate)]
pub struct UserRegisterDto {
    pub first_name: String,
    pub last_name: String,
    #[validate(length(
        min = 3,
        max = 20,
        message = "Username must be between 3 and 20 characters"
    ))]
    pub username: String,
    #[validate(email(message = "Email is not valid"))]
    pub email: String,
    #[validate(length(
        min = 3,
        max = 20,
        message = "Password must be between 3 and 20 characters"
    ))]
    pub phone: String,
    #[validate(length(
        min = 10,
        max = 13,
        message = "Phone must be between 10 and 13 characters"
    ))]
    pub password: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct UserReadDto {
    pub id: Uuid,
    pub first_name: String,
    pub last_name: String,
    pub username: String,
    pub email: String,
    pub phone: Option<String>,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl From<User> for UserReadDto {
    fn from(model: User) -> Self {
        Self {
            id: model.id,
            first_name: model.first_name,
            last_name: model.last_name,
            username: model.username,
            email: model.email,
            phone: model.phone,
            is_active: model.is_active,
            created_at: model
                .created_at
                .format(&Rfc3339)
                .unwrap_or_else(|e| {
                    error!(
                        "Failed to format created_at (user_id={}): {}",
                        model.id, e
                    );
                    "".to_string()
                }),
            updated_at: model
                .updated_at
                .format(&Rfc3339)
                .unwrap_or_else(|e| {
                    error!(
                        "Failed to format updated_at (user_id={}): {}",
                        model.id, e
                    );
                    "".to_string()
                }),
        }
    }
}

impl std::fmt::Debug for UserLoginDto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("User")
            .field("email", &self.email)
            .finish()
    }
}

impl std::fmt::Debug for UserRegisterDto {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("User")
            .field("first_name", &self.first_name)
            .field("last_name", &self.last_name)
            .field("username", &self.username)
            .field("email", &self.email)
            .field("phone", &self.phone)
            .finish()
    }
}