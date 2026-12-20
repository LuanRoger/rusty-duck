use crate::resolver::Resolution;
use worker::{Env, Response, Result};

const TEMPLATE_URL: &str = "https://assets.local/result-template/";
const UNAVAILABLE: &[u8] = b"Result unavailable";

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

// Only split the original template; query text can itself contain slot names.
fn fill(
    template: &str,
    title: &str,
    query: &str,
    value: Option<&str>,
    message: &str,
) -> Option<String> {
    let (head, rest) = template.split_once("%%TITLE%%")?;
    let (before_query, rest) = rest.split_once("%%QUERY%%")?;
    let (before_message, rest) = rest.split_once("%%MESSAGE%%")?;
    let (before_controls, rest) = rest.split_once("%%BEGIN_VALUE%%")?;
    let (controls, tail) = rest.split_once("%%END_VALUE%%")?;
    let (before_value, after_value) = controls.split_once("%%VALUE%%")?;
    let mut html = format!(
        "{head}{}{before_query}{}{before_message}{}{before_controls}",
        escape(title),
        escape(query),
        escape(message)
    );
    if let Some(value) = value {
        html.push_str(before_value);
        html.push_str(&escape(value));
        html.push_str(after_value);
    }
    html.push_str(tail);
    Some(html)
}

async fn template(env: &Env) -> Result<String> {
    let mut response = env.assets("ASSETS")?.fetch(TEMPLATE_URL, None).await?;
    if response.status_code() != 200 {
        return Err(worker::Error::RustError("Template unavailable".into()));
    }
    response.text().await
}

pub(crate) async fn respond(env: &Env, query: &str, result: Resolution) -> Result<Response> {
    let builder = Response::builder()
        .with_header("Cache-Control", "no-store")?
        .with_header("Content-Type", "text/html; charset=utf-8")?;
    let (status, title, value, message) = match result {
        Resolution::Inspect => return Ok(builder.empty()),
        Resolution::Skip => return Ok(builder.with_status(204).empty()),
        Resolution::Value(title, value) => (200, title, Some(value), String::new()),
        Resolution::Usage(message) => (400, "Invalid command", None, message),
        _ => {
            return Ok(builder.with_status(500).fixed(UNAVAILABLE.to_vec()));
        }
    };
    match template(env)
        .await
        .ok()
        .and_then(|html| fill(&html, title, query, value.as_deref(), &message))
    {
        Some(html) => Ok(builder.with_status(status).fixed(html.into_bytes())),
        None => Ok(builder.with_status(500).fixed(UNAVAILABLE.to_vec())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slots_are_literal_and_errors_omit_controls() {
        let template = "%%TITLE%% %%QUERY%% %%MESSAGE%%%%BEGIN_VALUE%%copy %%VALUE%%%%END_VALUE%%";
        assert_eq!(
            fill(template, "T", "<script>&%%VALUE%%", None, "usage").unwrap(),
            "T &lt;script&gt;&amp;%%VALUE%% usage"
        );
        assert_eq!(
            fill(template, "T", "q", Some("<b>"), "").unwrap(),
            "T q copy &lt;b&gt;"
        );
        assert!(fill("missing", "", "", None, "").is_none());
    }
}
