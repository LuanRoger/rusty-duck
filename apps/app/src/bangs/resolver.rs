use super::{DEFAULT_BANG_SYMBOL, DEFAULT_BANG_TRIGGER, index::destination};

#[derive(Debug)]
pub struct Resolver<'a> {
    trigger: &'a str,
    terms: &'a str,
}

#[derive(Debug)]
pub enum URLResult {
    Redirect(String),
    NotFound,
}

pub fn parse(query: &str) -> Resolver<'_> {
    match query.strip_prefix(DEFAULT_BANG_SYMBOL) {
        Some(input) => split_bang(input),
        None => Resolver {
            trigger: DEFAULT_BANG_TRIGGER,
            terms: query,
        },
    }
}

pub fn mount_url(resolver: Resolver) -> URLResult {
    build_url(resolver.trigger, resolver.terms).map_or(URLResult::NotFound, URLResult::Redirect)
}

fn split_bang(input: &str) -> Resolver<'_> {
    let (trigger, terms) = match input.split_once(char::is_whitespace) {
        Some((trigger, terms)) => (trigger, terms.trim()),
        None => (input, ""),
    };
    Resolver { trigger, terms }
}

pub(crate) fn resolve(input: &str) -> Option<String> {
    let Resolver { trigger, terms } = split_bang(input);
    build_url(trigger, terms)
}

pub(crate) fn default_search(query: &str) -> Option<String> {
    build_url(DEFAULT_BANG_TRIGGER, query)
}

fn build_url(trigger: &str, terms: &str) -> Option<String> {
    let (prefix, suffix) = destination(trigger)?;
    let encoded = urlencoding::encode(terms);
    let mut url = String::with_capacity(prefix.len() + encoded.len() + suffix.len());
    url.push_str(prefix);
    url.push_str(&encoded);
    url.push_str(suffix);
    Some(url)
}

#[test]
fn only_explicit_bangs_trim_terms() {
    let query = "Rust + café & tea";
    let explicit = resolve("g\u{2003} Rust + café & tea  ").unwrap();
    assert_eq!(Some(explicit.clone()), default_search(query));
    assert!(explicit.contains("Rust%20%2B%20caf%C3%A9%20%26%20tea"));
    assert_ne!(
        Some(explicit.clone()),
        default_search(" Rust + café & tea ")
    );
    assert!(
        matches!(mount_url(parse("!g Rust + café & tea")), URLResult::Redirect(url) if url == explicit)
    );
    assert!(matches!(mount_url(parse("!open")), URLResult::NotFound));
}
