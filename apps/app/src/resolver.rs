pub use crate::bangs::resolver::{Resolver, URLResult, mount_url, parse};

use crate::{
    actions::{self, Action},
    bangs, calculator, datetime,
};

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ResultKind {
    Calculation,
    DateTime,
    Action(&'static str),
}

pub(crate) struct ResolvedValue {
    pub kind: ResultKind,
    pub value: String,
}

pub(crate) enum Input<'a> {
    Bang(&'a str),
    Search(&'a str),
    Preview(ResolvedValue),
    Action(Action<'a>),
}

pub(crate) fn classify(query: &str) -> Input<'_> {
    if let Some(bang) = query.strip_prefix(bangs::DEFAULT_BANG_SYMBOL) {
        Input::Bang(bang)
    } else if query.starts_with(':') {
        Input::Action(actions::parse(query))
    } else if let Some(value) = datetime::evaluate(query) {
        Input::Preview(ResolvedValue {
            kind: ResultKind::DateTime,
            value,
        })
    } else if let Some(value) = calculator::evaluate(query) {
        Input::Preview(ResolvedValue {
            kind: ResultKind::Calculation,
            value,
        })
    } else {
        Input::Search(query)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Intent {
    Head,
    Prefetch,
    Get,
}

pub(crate) enum Resolution {
    Redirect(String),
    Result(ResolvedValue),
    Usage(String),
    NotFound,
    NoContent,
    Inspect,
    Failed,
}

pub(crate) fn resolve(input: Input, intent: Intent) -> Resolution {
    match input {
        Input::Search(query) => {
            bangs::default_search(query).map_or(Resolution::NotFound, Resolution::Redirect)
        }
        Input::Bang(bang) => {
            bangs::resolve(bang).map_or(Resolution::NotFound, Resolution::Redirect)
        }
        Input::Preview(_) if intent == Intent::Head => Resolution::Inspect,
        Input::Preview(result) => Resolution::Result(result),
        Input::Action(Action::Valid(command)) => match intent {
            Intent::Head => Resolution::Inspect,
            Intent::Prefetch => Resolution::NoContent,
            Intent::Get => match (command.execute)() {
                Some(value) => Resolution::Result(ResolvedValue {
                    kind: ResultKind::Action(command.title),
                    value,
                }),
                None => Resolution::Failed,
            },
        },
        Input::Action(action) => Resolution::Usage(action.usage()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_prefixes_take_priority_over_previews() {
        assert!(matches!(
            classify("!g now in iso"),
            Input::Bang("g now in iso")
        ));
        assert!(matches!(
            classify(":uuid 1+1"),
            Input::Action(Action::Invalid(_))
        ));
        assert!(matches!(classify(" 2026 "), Input::Search(" 2026 ")));
        assert!(matches!(
            resolve(classify("!inexistente 1+1"), Intent::Get),
            Resolution::NotFound
        ));
    }

    #[test]
    fn previews_keep_their_kind_and_skip_rendering_for_inspection() {
        for (query, expected) in [
            ("1+1", ResultKind::Calculation),
            ("now in iso", ResultKind::DateTime),
        ] {
            let Resolution::Result(result) = resolve(classify(query), Intent::Get) else {
                panic!("Expected result for {query}");
            };
            assert_eq!(result.kind, expected);
            assert!(matches!(
                resolve(classify(query), Intent::Head),
                Resolution::Inspect
            ));
        }
    }
}
