mod entry;
mod index;
pub(crate) mod resolver;
mod suggestions;

pub use entry::QUERY_PLACEHOLDER;
pub use index::get_bangs_fst;
pub(crate) use resolver::{default_search, resolve};
pub(crate) use suggestions::suggest;

pub const DEFAULT_BANG_SYMBOL: char = '!';
pub const DEFAULT_BANG_TRIGGER: &str = "g";
pub static DEFAULT_BANG_TRIGGER_SYMBOL: std::sync::LazyLock<String> =
    std::sync::LazyLock::new(|| format!("{DEFAULT_BANG_SYMBOL}{DEFAULT_BANG_TRIGGER}"));
