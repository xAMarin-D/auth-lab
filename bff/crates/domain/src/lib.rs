//! Reglas de negocio de autenticación. No conoce HTTP, SQL ni proveedores.

mod login_attempt;
mod secret;
mod session;
mod time;
mod user;

pub use login_attempt::{LoginAttempt, LoginAttemptError};
pub use secret::{SecretToken, TokenHash};
pub use session::{Session, SessionPolicy};
pub use time::Timestamp;
pub use user::{ExternalIdentity, IdentityProfile, User, UserId};
