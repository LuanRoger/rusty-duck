use std::sync::LazyLock;

use fst::{Automaton, IntoStreamer, Map, Streamer, automaton::Str};

use crate::assets::{BANGS_FST_FILE, URLS_FILE};

pub const DEFAULT_BANG_SYMBOL: char = '!';
pub const DEFAULT_BANG_TRIGGER: &str = "g";
pub const QUERY_PLACEHOLDER: &str = "{{{s}}}";
pub static DEFAULT_BANG_TRIGGER_SYMBOL: LazyLock<String> =
    LazyLock::new(|| format!("{}{}", DEFAULT_BANG_SYMBOL, DEFAULT_BANG_TRIGGER));
static BANGS_FST: LazyLock<Map<&'static [u8]>> =
    LazyLock::new(|| Map::new(BANGS_FST_FILE).expect("Was not possible to create FST map"));

pub fn get_bangs_fst(trigger: &str) -> Option<&'static str> {
    let packed = BANGS_FST.get(trigger)?;

    let offset = (packed >> 16) as usize;
    let length = (packed & u16::MAX as u64) as usize;
    let end = offset.checked_add(length)?;

    URLS_FILE.get(offset..end)
}

const SUGGESTION_LIMIT: usize = 10;
const POPULAR_TRIGGERS: [&str; 5] = [DEFAULT_BANG_TRIGGER, "yt", "gh", "w", "r"];

pub(crate) fn suggest_bangs(query: &str) -> Vec<String> {
    let Some(prefix) = query.strip_prefix(DEFAULT_BANG_SYMBOL) else {
        return Vec::new();
    };
    if prefix.is_empty() {
        return POPULAR_TRIGGERS
            .iter()
            .map(|trigger| format!("{DEFAULT_BANG_SYMBOL}{trigger}"))
            .collect();
    }
    if prefix.contains(char::is_whitespace) {
        return Vec::new();
    }

    let mut stream = BANGS_FST
        .search(Str::new(prefix).starts_with())
        .into_stream();
    let mut suggestions = Vec::with_capacity(SUGGESTION_LIMIT);
    while suggestions.len() < SUGGESTION_LIMIT {
        let Some((key, _)) = stream.next() else { break };
        if let Ok(trigger) = str::from_utf8(key) {
            suggestions.push(format!("{DEFAULT_BANG_SYMBOL}{trigger}"));
        }
    }
    suggestions
}
