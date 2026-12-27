import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { after, before, test } from "node:test";
import { gzipSync } from "node:zlib";
import { unstable_dev } from "wrangler";

const MAX_WASM_GZIP = 720 * 1024;
const options = {
    local: true,
    port: 0,
    persist: false,
    logLevel: "error",
    experimental: { disableExperimentalWarning: true, disableDevRegistry: true },
};
let worker;

before(async () => {
    worker = await unstable_dev("build/index.js", options);
});

after(async () => worker?.stop());

function request(path, q, options = {}) {
    return worker.fetch(`/${path}?${new URLSearchParams({ q })}`, {
        redirect: "manual",
        ...options,
    });
}

async function result(q, status = 200) {
    const response = await request("search", q);
    assert.equal(response.status, status);
    assert.equal(response.headers.get("content-type"), "text/html; charset=utf-8");
    assert.equal(response.headers.get("cache-control"), "no-store");
    assert.equal(response.headers.get("location"), null);
    return response.text();
}

function value(html) {
    return html.match(/<output id="result"[^>]*>([^<]+)<\/output>/)?.[1];
}

test("release WASM size", async () => {
    const size = gzipSync(await readFile("build/index_bg.wasm")).length;
    assert.ok(size <= MAX_WASM_GZIP, `WASM: ${size} gzip bytes`);
});

test("dynamic endpoints share GET, HEAD and method rejection", async () => {
    for (const path of ["/system", "/suggest?q=%21git", "/search?q=rust"]) {
        const get = await worker.fetch(path, { redirect: "manual" });
        const head = await worker.fetch(path, { method: "HEAD", redirect: "manual" });
        assert.equal(head.status, get.status);
        for (const name of ["content-type", "cache-control", "location"]) {
            assert.equal(head.headers.get(name), get.headers.get(name));
        }
        assert.equal(await head.text(), "");
        if (path.startsWith("/search")) {
            assert.equal(get.status, 307);
        } else {
            assert.equal(get.status, 200);
            assert.equal(head.headers.get("content-length"), String((await get.arrayBuffer()).byteLength));
        }
        const post = await worker.fetch(path, { method: "POST" });
        assert.equal(post.status, 405);
        assert.equal(post.headers.get("allow"), "GET,HEAD");
    }
    assert.equal((await worker.fetch("/result/")).status, 404);
});

test("suggestions preserve command, bang and browser-specific formats", async () => {
    for (const expected of [
        ["rust", []],
        ["!", ["!g", "!yt", "!gh", "!w", "!r"]],
        ["!git rust", []],
        [":u", [":uuid"], ["Gerar UUID v7"]],
        [":uuid", [":uuid"], ["Gerar UUID v7"]],
    ]) {
        const response = await request("suggest", expected[0]);
        assert.equal(response.headers.get("cache-control"), "no-store");
        assert.deepEqual(await response.json(), expected);
    }
    for (const agent of ["Firefox/140", "Version/19 Safari/605", "Chrome/140 Safari/537"]) {
        const response = await request("suggest", "1+1", { headers: { "User-Agent": agent } });
        const expected = agent.startsWith("Chrome")
            ? ["1+1", ["= 2"], [""], [], { "google:suggesttype": ["CALCULATOR"] }]
            : ["1+1", ["1+1"], ["2"]];
        assert.deepEqual(await response.json(), expected);
    }
});

test("search and suggestions reject missing, blank and duplicate queries", async () => {
    for (const route of ["search", "suggest"]) {
        for (const suffix of ["", "?q=+", "?q=a&q=b"]) {
            assert.equal((await worker.fetch(`/${route}${suffix}`)).status, 400);
        }
    }
});

test("ordinary queries and explicit bangs keep redirect priority", async () => {
    for (const [q, term] of [
        ["rust tutorial", "rust tutorial"],
        ["!g now in iso", "now in iso"],
        ["!g 1+1", "1+1"],
        ["2026-02-30T00:00:00Z to unix", "2026-02-30T00:00:00Z to unix"],
        ["100000!", "100000!"],
    ]) {
        const response = await request("search", q);
        assert.equal(response.status, 307, q);
        const location = new URL(response.headers.get("location"));
        assert.equal(location.searchParams.get("q"), term);
    }
    assert.equal((await request("search", "!inexistente")).status, 404);
});

test("calculator metadata and template output agree", async () => {
    for (const [q, expected, kind = "calculation"] of [
        ["1+1", "2"],
        ["5 km -> m", "5000 m"],
        ["32 °F to °C", "0 °C"],
        ["1797795025123 to iso", "2026-12-20T19:30:25.123Z", "datetime"],
    ]) {
        const response = await request("suggest", q);
        assert.equal(response.headers.get("content-type"), "application/x-suggestions+json");
        assert.deepEqual(await response.json(), [
            q, [`= ${expected}`], [""], [], { "google:suggesttype": ["CALCULATOR"] },
        ]);
        const html = await result(q);
        assert.equal(value(html), expected);
        assert.match(html, new RegExp(`<output id="result"[^>]*data-result-kind="${kind}"`));
    }
});

test("template reuse keeps user data and copy controls request-local", async () => {
    const first = value(await result(":uuid"));
    assert.match(first, /^[\da-f]{8}-[\da-f]{4}-7[\da-f]{3}-[89ab][\da-f]{3}-[\da-f]{12}$/);
    const error = await result(":uuid <script>%%VALUE%%</script>", 400);
    assert.ok(error.includes("&lt;script&gt;%%VALUE%%&lt;/script&gt;"));
    assert.doesNotMatch(error, /id="(copy|result)"/);
    assert.ok(!error.includes(first));
    const second = await result(":uuid");
    assert.notEqual(value(second), first);
    assert.match(second, /id="copy"/);
    assert.match(second, /<output id="result"[^>]*data-result-kind="action"/);
});

test("HEAD preserves status without a body or invented length", async () => {
    for (const [q, status] of [["1+1", 200], ["now in iso", 200], [":uuid", 200], [":uuid v4", 400]]) {
        const response = await request("search", q, { method: "HEAD" });
        assert.equal(response.status, status);
        assert.equal(response.headers.get("content-length"), null);
        assert.equal(await response.text(), "");
    }
    const prefetch = await request("search", ":uuid", { headers: { "Sec-Purpose": "prefetch" } });
    assert.equal(prefetch.status, 204);
});

test("HEAD and redirects work even when the template is unavailable", async t => {
    const missing = await unstable_dev("build/index.js", { ...options, assets: "public" });
    t.after(() => missing.stop());
    const path = "/search?q=1%2B1";
    assert.equal((await missing.fetch(path, { method: "HEAD" })).status, 200);
    const redirect = await missing.fetch("/search?q=rust", { redirect: "manual" });
    assert.equal(redirect.status, 307);
    const failure = await missing.fetch(path);
    assert.equal(failure.status, 500);
    assert.equal(await failure.text(), "Result unavailable");
});
