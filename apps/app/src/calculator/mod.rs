mod budget;
mod parser;
#[cfg(test)]
mod tests;
mod vocabulary;

use std::borrow::Cow;

use budget::Budget;
use fend_core::{Context, evaluate_preview_with_interrupt};
pub(crate) use parser::should_attempt;

const MAX_BYTES: usize = 256;

fn multiline(s: &str) -> bool {
    s.contains(['\r', '\n', '\u{85}', '\u{2028}', '\u{2029}'])
}

pub(crate) fn evaluate(query: &str) -> Option<String> {
    if !should_attempt(query) {
        return None;
    }
    let q = query.trim();
    let budget = Budget::new();
    let input = if q.contains("->") {
        Cow::Owned(q.replace("->", " to "))
    } else {
        Cow::Borrowed(q)
    };
    let result = evaluate_preview_with_interrupt(&input, &Context::new(), &budget);
    let text = result.get_main_result();
    if budget.exhausted()
        || text.trim().is_empty()
        || text.trim() == q
        || multiline(text)
        || text.len() > MAX_BYTES
    {
        return None;
    }
    Some(text.to_owned())
}
