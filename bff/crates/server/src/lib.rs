//! Raíz de composición: el único lugar que conoce todas las piezas.

mod composition;
mod config;

pub use composition::build_router;
pub use config::{Config, PublicUrl};
