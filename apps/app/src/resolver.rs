use crate::{
    actions::{self, Action},
    bang::{DEFAULT_BANG_SYMBOL, DEFAULT_BANG_TRIGGER, QUERY_PLACEHOLDER, get_bangs_fst},
    calculator, datetime,
};
use urlencoding::encode;

pub(crate) enum Input<'a> {
    Bang,
    Search,
    DateTime(String),
    Calculation(String),
    Action(Action<'a>),
}

pub(crate) fn classify(query: &str) -> Input<'_> {
    if query.starts_with(DEFAULT_BANG_SYMBOL) {
        Input::Bang
    } else if query.starts_with(':') {
        Input::Action(actions::parse(query))
    } else if let Some(value) = datetime::evaluate(query) {
        Input::DateTime(value)
    } else if let Some(value) = calculator::evaluate(query) {
        Input::Calculation(value)
    } else {
        Input::Search
    }
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Intent {
    Head,
    Prefetch,
    Get,
}

pub(crate) enum Resolution {
    Destination(URLResult),
    Value(&'static str, String),
    Usage(String),
    Inspect,
    Skip,
    Failed,
}

pub(crate) fn resolve(query: &str, input: Input, intent: Intent) -> Resolution {
    match input {
        Input::Search | Input::Bang => Resolution::Destination(mount_url(parse(query))),
        Input::DateTime(value) => Resolution::Value("Date & time", value),
        Input::Calculation(value) => Resolution::Value("Calculation", value),
        Input::Action(Action::Valid(cmd)) => match intent {
            Intent::Head => Resolution::Inspect,
            Intent::Prefetch => Resolution::Skip,
            Intent::Get => match (cmd.execute)() {
                Some(value) => Resolution::Value(cmd.title, value),
                None => Resolution::Failed,
            },
        },
        Input::Action(action) => Resolution::Usage(action.usage()),
    }
}

#[derive(Debug)]
pub struct Resolver<'a> {
    query: &'a str,
    url: Option<&'static str>,
}

#[derive(Debug)]
pub enum URLResult {
    Redirect(String),
    NotFound,
}

impl<'a> Resolver<'a> {
    fn new(query: &'a str, url: Option<&'static str>) -> Self {
        Resolver { query, url }
    }
}

pub fn parse<'a>(query: &'a str) -> Resolver<'a> {
    let (bang, query) = split_query(query);
    let url = get_bangs_fst(bang);

    Resolver::new(query, url)
}

pub fn mount_url(resolver: Resolver) -> URLResult {
    match resolver.url {
        Some(url) => {
            let Some((prefix, suffix)) = url.split_once(QUERY_PLACEHOLDER) else {
                return URLResult::NotFound;
            };
            let query = encode(resolver.query);
            let mut result = String::with_capacity(prefix.len() + query.len() + suffix.len());

            result.push_str(prefix);
            result.push_str(&query);
            result.push_str(suffix);
            URLResult::Redirect(result)
        }
        None => URLResult::NotFound,
    }
}

fn split_query(query: &str) -> (&str, &str) {
    let Some(rest) = query.strip_prefix(DEFAULT_BANG_SYMBOL) else {
        return (DEFAULT_BANG_TRIGGER, query);
    };

    match rest.find(char::is_whitespace) {
        Some(index) => (&rest[..index], rest[index..].trim()),
        None => (rest, ""),
    }
}
