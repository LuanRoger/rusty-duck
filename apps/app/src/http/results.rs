use crate::resolver::{ResolvedValue, ResultKind};
use std::sync::OnceLock;
use worker::{Env, Response, ResponseBuilder, Result};

const TEMPLATE_URL: &str = "https://assets.local/result/";
const UNAVAILABLE: &[u8] = b"Result unavailable";
static TEMPLATE: OnceLock<ResultTemplate> = OnceLock::new();

fn push_escaped(output: &mut String, text: &str) {
    let mut start = 0;
    for (index, byte) in text.bytes().enumerate() {
        let entity = match byte {
            b'&' => "&amp;",
            b'<' => "&lt;",
            b'>' => "&gt;",
            b'"' => "&quot;",
            b'\'' => "&#39;",
            _ => continue,
        };
        output.push_str(&text[start..index]);
        output.push_str(entity);
        start = index + 1;
    }
    output.push_str(&text[start..]);
}

struct ResultTemplate {
    size: usize,
    head: Box<str>,
    before_query: Box<str>,
    before_message: Box<str>,
    before_controls: Box<str>,
    before_kind: Box<str>,
    before_value: Box<str>,
    after_value: Box<str>,
    tail: Box<str>,
}

impl ResultTemplate {
    fn parse(template: &str) -> Option<Self> {
        let (head, rest) = template.split_once("%%TITLE%%")?;
        let (before_query, rest) = rest.split_once("%%QUERY%%")?;
        let (before_message, rest) = rest.split_once("%%MESSAGE%%")?;
        let (before_controls, rest) = rest.split_once("%%BEGIN_VALUE%%")?;
        let (before_kind, rest) = rest.split_once("%%RESULT_KIND%%")?;
        let (before_value, rest) = rest.split_once("%%VALUE%%")?;
        let (after_value, tail) = rest.split_once("%%END_VALUE%%")?;
        Some(Self {
            size: template.len(),
            head: head.into(),
            before_query: before_query.into(),
            before_message: before_message.into(),
            before_controls: before_controls.into(),
            before_kind: before_kind.into(),
            before_value: before_value.into(),
            after_value: after_value.into(),
            tail: tail.into(),
        })
    }

    fn render(
        &self,
        title: &str,
        query: &str,
        result: Option<(&str, &str)>,
        message: &str,
    ) -> String {
        let mut html = String::with_capacity(
            self.size
                + query.len()
                + result.map_or(0, |(kind, value)| kind.len() + value.len())
                + message.len(),
        );
        html.push_str(&self.head);
        push_escaped(&mut html, title);
        html.push_str(&self.before_query);
        push_escaped(&mut html, query);
        html.push_str(&self.before_message);
        push_escaped(&mut html, message);
        html.push_str(&self.before_controls);
        if let Some((kind, value)) = result {
            html.push_str(&self.before_kind);
            push_escaped(&mut html, kind);
            html.push_str(&self.before_value);
            push_escaped(&mut html, value);
            html.push_str(&self.after_value);
        }
        html.push_str(&self.tail);
        html
    }
}

async fn template(env: &Env) -> Result<&'static ResultTemplate> {
    if let Some(cached) = TEMPLATE.get() {
        return Ok(cached);
    }
    let mut response = env.assets("ASSETS")?.fetch(TEMPLATE_URL, None).await?;
    if response.status_code() != 200 {
        return Err(worker::Error::RustError("Template unavailable".into()));
    }
    let parsed = ResultTemplate::parse(&response.text().await?)
        .ok_or_else(|| worker::Error::RustError("Invalid result template".into()))?;
    Ok(TEMPLATE.get_or_init(|| parsed))
}

fn html_response(status: u16) -> Result<ResponseBuilder> {
    Response::builder()
        .with_status(status)
        .with_header("Cache-Control", "no-store")?
        .with_header("Content-Type", "text/html; charset=utf-8")
}

pub(super) fn empty(status: u16) -> Result<Response> {
    Ok(html_response(status)?.empty())
}

pub(super) fn failure() -> Result<Response> {
    Ok(html_response(500)?.fixed(UNAVAILABLE.to_vec()))
}

pub(super) async fn value(env: &Env, query: &str, result: ResolvedValue) -> Result<Response> {
    let (title, kind) = match result.kind {
        ResultKind::Calculation => ("Calculation", "calculation"),
        ResultKind::DateTime => ("Date & time", "datetime"),
        ResultKind::Action(title) => (title, "action"),
    };
    let Ok(template) = template(env).await else {
        return failure();
    };
    let html = template.render(title, query, Some((kind, &result.value)), "");
    Ok(html_response(200)?.fixed(html.into_bytes()))
}

pub(super) async fn usage(env: &Env, query: &str, message: &str) -> Result<Response> {
    let Ok(template) = template(env).await else {
        return failure();
    };
    let html = template.render("Invalid command", query, None, message);
    Ok(html_response(400)?.fixed(html.into_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slots_are_literal_and_errors_omit_controls() {
        let template = ResultTemplate::parse(
            "%%TITLE%% %%QUERY%% %%MESSAGE%%%%BEGIN_VALUE%%%%RESULT_KIND%% copy %%VALUE%%%%END_VALUE%%",
        )
        .unwrap();
        assert_eq!(
            template.render("T", "<script>&%%VALUE%%", None, "usage"),
            "T &lt;script&gt;&amp;%%VALUE%% usage"
        );
        assert_eq!(
            template.render("T", "π", Some(("calculation", "<b>\"'")), ""),
            "T π calculation copy &lt;b&gt;&quot;&#39;"
        );
        assert!(ResultTemplate::parse("missing").is_none());
    }
}
