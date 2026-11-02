pub mod routes;
pub mod views;

/// Whether review tooling was compiled in. Read by tests and by `/__health`.
pub const PREVIEW_COMPILED: bool = cfg!(feature = "preview");
