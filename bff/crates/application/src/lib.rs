//! Casos de uso y puertos. Depende solo del dominio; los adaptadores
//! implementan los puertos desde afuera.

mod error;
pub mod ports;
mod session_authenticator;
mod use_cases;

pub use error::AuthError;
pub use session_authenticator::SessionAuthenticator;
pub use use_cases::{
    begin_login::{BeginLogin, LoginStarted},
    complete_login::{CompleteLogin, LoginCallback},
    get_current_user::{CurrentUser, GetCurrentUser},
    logout::Logout,
};
