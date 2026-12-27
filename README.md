# Rusty Duck

Search a specific site, convert units, check a timestamp, or generate a UUID from your address bar. Rusty Duck sends ordinary searches to Google and handles calculations and commands directly.

[Try Rusty Duck](https://search.luanroger.dev/) · [Browse bangs](https://search.luanroger.dev/bangs/) · [Set up your browser](#browser-setup)

## Try it out

Click a query to run it, or type it into [Rusty Duck](https://search.luanroger.dev/).

| Query | What happens |
| --- | --- |
| [`!yt rust`](https://search.luanroger.dev/search?q=%21yt+rust) | Search YouTube for **rust** |
| [`!gh workers-rs`](https://search.luanroger.dev/search?q=%21gh+workers-rs) | Search GitHub for **workers-rs** |
| [`15% of 200`](https://search.luanroger.dev/search?q=15%25+of+200) | Calculate `30` |
| [`5 km to m`](https://search.luanroger.dev/search?q=5+km+to+m) | Convert to `5000 m` |
| [`255 to hex`](https://search.luanroger.dev/search?q=255+to+hex) | Convert to `ff` |
| [`now in iso`](https://search.luanroger.dev/search?q=now+in+iso) | Get the current UTC timestamp |
| [`:uuid`](https://search.luanroger.dev/search?q=%3Auuid) | Generate a UUID v7 |

Choose **Copy** to copy just the result. Enable **Auto-copy** to try copying future results when the page gains focus. If the browser blocks clipboard access, use **Copy** or select the result manually.

## Browser setup

You can use the website directly or add Rusty Duck to your browser without an extension.

1. Open your browser's search engine settings and add a custom search engine.
2. Enter **Rusty Duck** as the name and choose a shortcut such as `rd`.
3. Paste the search URL below. To use bangs and commands directly in the address bar, make Rusty Duck your default search engine.

```text
https://search.luanroger.dev/search?q=%s
```

### Address bar suggestions

For suggestions, visit the [home page](https://search.luanroger.dev/) and add the engine through your browser's [OpenSearch](https://search.luanroger.dev/opensearch.xml) discovery feature where supported. A manually configured search URL alone does not specify a suggestions endpoint.

If your browser has a separate field for suggestions and uses `%s` for the query, enter:

```text
https://search.luanroger.dev/suggest?q=%s
```

Try `!` for popular bangs, `!git` for matching shortcuts, or `:u` for the UUID command. Chromium can display calculation and date previews using its `CALCULATOR` suggestion format. Other browsers may hide the preview. Press Enter to get the result even if no preview appears.

## How queries work

- **Bangs** are [DuckDuckGo-style shortcuts](https://duckduckgo.com/bangs) at the start of a query. A bang takes priority over calculations and commands. Use `!g 1+1` to search Google for the literal expression.
- **Commands** start with `:`. Use `:uuid` without arguments. Suggestions never generate a UUID. Reloading the result generates another one. Unknown commands and invalid arguments show help.
- **Dates and calculations** need no prefix. Rusty Duck evaluates supported expressions with [Fend](https://github.com/printfn/fend) in a fresh context per request. The calculator accepts up to 256 bytes and limits evaluation work. It has no saved variables, randomness, or exchange-rate service.
- **Everything else** goes to Google. This includes standalone numbers like `2026`, ordinary text like `uuid v7`, and expressions that fail validation or exceed the evaluation budget.

### Date and time

A preview of `now in iso` reflects the time of the suggestion request. Pressing Enter requests a fresh timestamp.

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

## Privacy

When suggestions are enabled, your browser may send **partial queries** to Rusty Duck before you press Enter. The suggestions endpoint processes them in the Worker without forwarding them to search providers. Disable search suggestions in your browser to avoid these requests.

When you submit a search or bang, your browser follows a redirect to the destination site with your search terms. Calculations, date conversions, and commands return a result page directly from Rusty Duck. Queries appear in URLs and may remain in browser history.

The request handlers do not explicitly log queries. [Wrangler configuration](apps/app/wrangler.toml) disables Workers observability by default. This setting does not control browser history, destination sites, or infrastructure outside the application. If you enable request logging on your own deployment, treat URLs as sensitive.

Suggestion responses and result pages use `Cache-Control: no-store`. The auto-copy preference is stored in your browser's local storage.

## How it works

A [Rust Worker](apps/app) compiled to WebAssembly handles dynamic requests on Cloudflare. [Astro](apps/web) builds the home page, bang directory, and a reusable HTML result template. The Worker fills that template with escaped text and returns the result in the same request.

Both builds read [`data/bangs.json`](data/bangs.json). The [Rust build script](apps/app/build.rs) compiles shortcuts into a finite state transducer (FST) and deduplicates destination URLs. The [web build](apps/web/plugins/bang-index.mjs) precomputes a Fuse.js index for the bang directory. A Web Worker searches that index off the main thread.

## HTTP reference

All three endpoints accept `GET` and `HEAD`. Other methods return `405`. Both query endpoints require exactly one non-blank `q` parameter and ignore unrelated parameters. Encode a literal plus sign as `%2B`, as in `1%2B1`.

| Request | Response |
| --- | --- |
| `/search?q=rust` or `/search?q=%21yt+rust` | `307` redirect to the search provider |
| `/search?q=1%2B1` | `200` HTML result containing `2` |
| `/search?q=%3Auuid+v4` | `400` HTML with command usage |
| `/search?q=%21inexistente` | `404` for an unknown bang |
| `/suggest?q=%21git` | `200` JSON with up to 10 matching triggers in lexicographic order |
| `/search?q=`, `/suggest`, or `/search?q=a&q=b` | `400` for a blank, missing, or duplicate query |
| `/system` | `200` with `{"message":"OK"}` |

Suggestion responses start with `[originalQuery, suggestions]` and may include descriptions and browser-specific metadata. Plain text and bangs with search terms return an empty suggestion list. For `:uuid`, `HEAD` and requests marked as prefetch skip generation.

## Local development

### Requirements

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

### Run locally

From the repository root:

```sh
pnpm install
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

### Run checks

```sh
cd apps/app
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cd ../..
pnpm build
pnpm test
pnpm --filter app run deploy --dry-run
```

Build before running `pnpm test`. The integration tests use the compiled Worker and generated Astro assets. The dry run validates the bundle without uploading it.

## Deployment

The [GitHub Actions workflow](.github/workflows/deploy.yml) checks Rust, builds both workspaces, tests the generated assets and Worker, and validates the Wrangler bundle on pull requests and pushes to `main`. Successful pushes to `main` deploy the Worker and static assets together.

Configure `CLOUDFLARE_API_TOKEN` as a GitHub Actions secret and `CLOUDFLARE_ACCOUNT_ID` as a GitHub Actions repository variable. Scope the token to the target Cloudflare account with **Workers Scripts: Edit** permission.

For a self-hosted instance, update the search and suggestion URLs in [`opensearch.xml`](apps/web/public/opensearch.xml) to point to your domain before building.

## Contributing

For a bug report, include a minimal example, the expected result, and what happened. For suggestion issues, include the browser and version. Replace any private search terms with sample data before [opening an issue](https://github.com/LuanRoger/rusty-duck/issues).

For changes to bangs, edit the shared JSON file and run the checks above to verify both indexes.

## AI policy

[WRITE](https://0rwx.com) — AI has read-write permissions.
