use worker::{Request, Response, Result};

use crate::{bangs, resolver::Input};

#[derive(serde::Serialize)]
struct SuggestionMetadata {
    #[serde(rename = "google:suggesttype")]
    types: [&'static str; 1],
}

const CALCULATOR_METADATA: SuggestionMetadata = SuggestionMetadata {
    types: ["CALCULATOR"],
};

pub(super) fn response(req: &Request, query: &str, input: Input) -> Result<Response> {
    let mut response = match input {
        Input::Bang(prefix) => Response::from_json(&(query, bangs::suggest(prefix))),
        Input::Search(_) => Response::from_json(&(query, Vec::<String>::new())),
        Input::Action(action) => {
            let (commands, descriptions) = action.suggestions();
            Response::from_json(&(query, commands, descriptions))
        }
        Input::Preview(result) => {
            let ua = req.headers().get("User-Agent")?.unwrap_or_default();
            preview(query, &result.value, &ua)
        }
    }?;
    response
        .headers_mut()
        .set("Content-Type", "application/x-suggestions+json")?;
    Ok(response)
}

fn preview(query: &str, value: &str, ua: &str) -> Result<Response> {
    if ua.contains("Firefox/") || ua.contains("Safari/") && !ua.contains("Chrome/") {
        return Response::from_json(&(query, [query], [value]));
    }
    let descriptions = [""];
    let urls: [&str; 0] = [];
    Response::from_json(&(
        query,
        [format!("= {value}")],
        descriptions,
        urls,
        CALCULATOR_METADATA,
    ))
}
