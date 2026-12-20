#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UserId(String);

impl UserId {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Identidad en el proveedor. `issuer` + `subject` es la clave estable;
/// el correo puede cambiar o reasignarse, por eso nunca identifica al usuario.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExternalIdentity {
    pub issuer: String,
    pub subject: String,
}

/// Datos ya verificados por el proveedor de identidad.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentityProfile {
    pub identity: ExternalIdentity,
    pub email: Option<String>,
    pub display_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub id: UserId,
    pub profile: IdentityProfile,
}
