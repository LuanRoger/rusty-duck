use fst::{Automaton, IntoStreamer, Streamer, automaton::Str};

use super::{DEFAULT_BANG_SYMBOL, DEFAULT_BANG_TRIGGER, index::BANGS_FST};

const SUGGESTION_LIMIT: usize = 10;
const POPULAR_TRIGGERS: [&str; 5] = [DEFAULT_BANG_TRIGGER, "yt", "gh", "w", "r"];

pub(crate) fn suggest(prefix: &str) -> Vec<String> {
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
