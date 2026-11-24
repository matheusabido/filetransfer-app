pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Sync + Send>>;

#[cfg(feature = "gui")]
pub mod client;
