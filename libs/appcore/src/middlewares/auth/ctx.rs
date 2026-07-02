use uuid::Uuid;

use crate::jwt::token::AccessClaims;


/// Authenticated user information extracted from JWT
#[derive(Debug, Clone)]
pub struct AuthUserCtx {
    pub id: Uuid,
    pub email: String,
    pub roles: Vec<String>,
    pub accounts: Vec<String>
}

impl From<AccessClaims> for AuthUserCtx {
    fn from(claims: AccessClaims) -> Self {
        Self {
            id: claims.sub,
            email: claims.email,
            roles: claims.roles,
            accounts: claims.accounts
        }
    }
}

impl AuthUserCtx {
    /// Check if user has a specific role
    pub fn has_role(&self, role: &str) -> bool {
        self.roles.iter().any(|r| r == role)
    }

    /// Check if user has any of the specified roles
    pub fn has_any_role(&self, roles: &[&str]) -> bool {
        roles.iter().any(|role| self.has_role(role))
    }
}