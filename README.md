# rusty-duck

A lightweight [DuckDuckGo-style bang](https://duckduckgo.com/bangs) redirect service written in Rust and deployed as a Cloudflare Worker.

`rusty-duck` resolves leading bangs against a JSON file. It also calculates expressions, converts units and generates UUIDs. Ordinary searches use Google (`!g`) by default.

## Technology

- [Rust](https://www.rust-lang.org/)
- [workers-rs](https://github.com/cloudflare/workers-rs) for native Cloudflare Workers request and response handling
- [Wrangler](https://developers.cloudflare.com/workers/wrangler/) for local development and deployment

## Try it out!

Access https://search.luanroger.dev/search?q=!yt+rust+cloudflare+workers.

The query is resolved against an embedded bang data set and redirected to the matching search provider, check the [`bangs.json`](data/bangs.json).

To use in your browser, register rusty-duck as a search engine in your browser's settings.

```
https://search.luanroger.dev/search?q=%s
```

### Search responses

`/search` requires exactly one non-blank `q` parameter. Other parameters are ignored.

| Request | Response |
| --- | --- |
| `/search?q=rust` | `307` redirect to the default provider (Google) |
| `/search?q=!yt+rust` | `307` redirect to YouTube |
| `/search?q=1%2B1` | `200` HTML with `2` |
| `/search?q=5+km+to+m` | `200` HTML with `5000 m` |
| `/search?q=now+in+iso` | `200` HTML with the current UTC timestamp |
| `/search?q=%3Auuid` | `200` HTML with a fresh UUID v7 |
| `/search?q=%3Auuid+v4` | `400` HTML with command usage |
| `/search` or `/search?foo=bar` | `400` — missing `q` |
| `/search?q=` or `/search?q=+` | `400` — blank `q` |
| `/search?q=a&q=b` | `400` — duplicate `q` |
| `/search?q=!banginexistente` | `404` — no search destination found |

Leading `:` reserves a query for commands. Unknown commands show help. Only a valid GET executes `:uuid`; reload generates a new value. HEAD and marked prefetch requests skip generation. Results are served directly at `/search` with `Cache-Control: no-store`.

Click **Copy** to copy just the result. **Auto-copy** stores an opt-in preference in this browser. Clipboard access requires a secure context and can be blocked; the manual button remains available.

### Date and time

Type `now in iso` directly into the address bar. The preview shows the time when the browser requested suggestions. Pressing Enter or selecting the Chromium calculator suggestion asks `/search` for a fresh result.

| Query | Result |
| --- | --- |
| `now in utc` | Current time as `HH:MM:SS UTC` |
| `today in iso` | Current UTC date as `YYYY-MM-DD` |
| `now in unix` or `now in unix ms` | Seconds or milliseconds since the Unix epoch |
| `now in rfc2822` | Current date and time with offset `+0000` |
| `1797795025 to iso` | `2026-12-20T19:30:25.000Z` |
| `1797795025123 to iso` | `2026-12-20T19:30:25.123Z` |
| `2026-12-20T19:30:25Z to unix` | `1797795025` |
| `2026-12-20T19:30:25.123Z to unix ms` | `1797795025123` |

Use `in` or `to`. Keywords ignore case and extra whitespace. `epoch` and `timestamp` are aliases for `unix`, including with `ms`. `iso8601`, `iso 8601` and `rfc 2822` also work.

Numeric inputs must contain exactly 10 digits for seconds or 13 for milliseconds. ISO timestamps require `Z` or an explicit offset such as `-03:00`. All output uses UTC. For formats other than ISO, `today` means midnight UTC. Invalid dates and incomplete queries fall through to normal search.

### OpenSearch suggestions

Browsers that discover [Rusty Duck via OpenSearch](https://search.luanroger.dev/opensearch.xml) can request suggestions from `GET /suggest?q=%21git`. Responses start with `[originalQuery, suggestions]` and may include descriptions and browser metadata. The same `q` validation applies as for `/search`.

- `!` returns a short list of popular bangs.
- `!git` returns up to 10 matching triggers in lexicographic order, using the existing FST.
- Arithmetic and unit conversions return a [Fend](https://github.com/printfn/fend) preview. Chromium's `CALCULATOR` suggestion displays `= 5000 m` for `5 km to m` and submits the original expression. URL-encode literal `+` as `%2B`.
- `:u` suggests `:uuid` without generating a UUID.
- Plain text, unknown bangs, bangs followed by whitespace and invalid or over-budget calculations return no suggestions.

Calculations use a fresh context per query, with no exchange-rate service, randomness or saved variables. The calculator accepts at most 256 bytes of input.

When search suggestions are enabled, the browser may send **any partial query** before you press Enter. The Worker does not log these queries or forward them to search providers, and sends `Cache-Control: no-store`. To avoid sending partial queries, disable search suggestions in your browser or configure only the manual search URL above.

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) with the `wasm32-unknown-unknown` target
- [Node.js](https://nodejs.org/) 26 (the version used in CI)
- [pnpm](https://pnpm.io/) 12.21 or later in the 12.x series
- [`worker-build`](https://crates.io/crates/worker-build) 0.9.0
- A Cloudflare account for deployment

Install the Rust WebAssembly target and Worker build tool:

```sh
rustup target add wasm32-unknown-unknown
cargo install worker-build --version 0.9.0 --locked
```

## Local development

Install the JavaScript tooling:

```sh
pnpm install
```

Start the Worker locally with Wrangler:

```sh
pnpm dev
```

Turbo builds the Worker and Astro separately before starting Wrangler. Wrangler serves `apps/web/dist` directly as Worker Static Assets. Use the Astro dev server for frontend hot reload; to update the integrated Wrangler preview, rebuild the changed workspace from another terminal with `pnpm --filter web build` or `pnpm --filter app build`.

Cargo builds only the Rust code and regenerates its embedded bang database when `data/bangs.json` changes. It does not run Astro or require Node.js or pnpm.

Wrangler serves the Worker at `http://localhost:8787` by default. Open `/` for the home page, or test the health endpoint and a redirect with:

```sh
curl http://localhost:8787/system
curl -i 'http://localhost:8787/suggest?q=%21git'
curl -i 'http://localhost:8787/search?q=!g+rust+language'
curl -G --data-urlencode 'q=2+2' http://localhost:8787/suggest
```

Application messages written with `worker::console_log!` appear in the Wrangler terminal.

## CI and deployment

GitHub Actions runs `pnpm build` (Turbo) and a Wrangler dry run on pull requests and pushes to `main`. After those checks pass on `main`, Wrangler deploys the Worker and Astro assets together. There is no separate web deployment.

Configure `CLOUDFLARE_API_TOKEN` as a GitHub Actions secret and `CLOUDFLARE_ACCOUNT_ID` as a GitHub Actions repository variable. Scope the token to the target Cloudflare account with **Workers Scripts: Edit** permission.

To validate the same bundle locally without uploading it:

```sh
pnpm build
pnpm --filter app run deploy --dry-run
```

## Observability

Cloudflare observability, persisted logs, and traces are disabled by default in `wrangler.toml`. To retain production logs in Cloudflare, enable the relevant `[observability]` and `[observability.logs]` options before deploying. Be mindful that search queries may contain sensitive information and are currently included in the request handler's console output.

## AI Policy

**WRITE**: AI has read-write permissions

<img src="https://0rwx.com/static/AI-W-dark.png" width="64" />

[See more](https://0rwx.com)
