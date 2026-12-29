import assert from "node:assert/strict";
import { readFile, readdir } from "node:fs/promises";
import test from "node:test";
import { gzipSync } from "node:zlib";
import Fuse from "fuse.js";

const MAX_WORKER_GZIP = 320 * 1024;
const assets = new URL("../dist/_astro/", import.meta.url);
const workerName = (await readdir(assets)).find(name => /^bangs-.*\.js$/.test(name));
const worker = new URL(workerName, assets);

test("bangs worker size", async () => {
    const size = gzipSync(await readFile(worker)).length;
    assert.ok(size <= MAX_WORKER_GZIP, `Bangs worker: ${size} gzip bytes`);
});

test("only pages linked in the navbar have an active tab", async () => {
    for (const [page, activeTab] of [["", "search"], ["bangs/", "bangs"], ["commands/", "commands"], ["result/", null]]) {
        const html = await readFile(new URL(`../dist/${page}index.html`, import.meta.url), "utf8");
        for (const tab of ["search", "bangs", "commands"]) {
            const link = html.match(new RegExp(`<a\\b[^>]*\\bid="${tab}-tab"[^>]*>`))?.[0];
            assert.ok(link, `Missing ${tab} tab on /${page}`);
            assert.equal(/\btab-active\b/.test(link), tab === activeTab, `Active ${tab} tab on /${page}`);
            assert.equal(link.includes('aria-current="page"'), tab === activeTab, `Current ${tab} tab on /${page}`);
        }
    }
});

test("public pages have distinct metadata and the result template stays noindex", async () => {
    const socialTitles = new Set();
    const descriptions = new Set();
    for (const [page, pageTitle] of [
        ["", "Rusty Duck — Search, Bangs & Quick Commands"],
        ["bangs/", "Search Bang Shortcuts | Rusty Duck"],
        ["commands/", "Address Bar Commands | Rusty Duck"],
    ]) {
        const html = await readFile(new URL(`../dist/${page}index.html`, import.meta.url), "utf8");
        const [head] = html.split("</head>");
        const socialTitle = head.match(/<meta property="og:title" content="([^"]+)"/)?.[1];
        const description = head.match(/<meta name="description" content="([^"]+)"/)?.[1];
        const canonical = new URL(head.match(/<link rel="canonical" href="([^"]+)"/)?.[1]);
        const image = new URL("/og-image.png", canonical);

        const title = head.match(/<title>([^<]+)<\/title>/)?.[1]?.replace(/&(?:amp|#38|#x26);/gi, "&");
        assert.equal(title, pageTitle);
        assert.ok(socialTitle && socialTitle.endsWith(" | Rusty Duck"), `Missing descriptive social title on /${page}`);
        assert.ok(head.includes(`<meta name="twitter:title" content="${socialTitle}"`));
        assert.ok(description, `Missing description on /${page}`);
        socialTitles.add(socialTitle);
        descriptions.add(description);
        assert.equal(canonical.href, `${canonical.origin}/${page}`);
        assert.ok(head.includes(`<meta property="og:url" content="${canonical.href}"`));
        assert.ok(head.includes(`<meta property="og:image" content="${image.href}"`));
        assert.ok(head.includes('<meta name="twitter:card" content="summary_large_image"'));
        assert.ok(head.includes(`<meta name="twitter:image" content="${image.href}"`));

        const structuredData = [...head.matchAll(/<script\b[^>]*\btype="application\/ld\+json"[^>]*>([\s\S]*?)<\/script>/g)];
        assert.equal(structuredData.length, page === "" ? 1 : 0);
        if (page === "") {
            assert.deepEqual(JSON.parse(structuredData[0][1]), {
                "@context": "https://schema.org",
                "@type": "WebSite",
                name: "Rusty Duck",
                url: canonical.href,
                description: description.replace(/&#(?:39|x27);|&apos;/gi, "'"),
            });
        }
    }
    assert.equal(socialTitles.size, 3);
    assert.equal(descriptions.size, 3);

    const result = await readFile(new URL("../dist/result/index.html", import.meta.url), "utf8");
    assert.ok(result.includes('<meta name="robots" content="noindex,nofollow"'));
    assert.ok(!result.includes('rel="canonical"'));
    assert.ok(!result.includes('application/ld+json'));
    assert.ok(result.includes("<title>Rusty Duck</title>"));
});

test("precomputed index preserves every row and Fuse ranking", async t => {
    const all = JSON.parse(await readFile("../../data/bangs.json", "utf8"));
    const compact = all.map(({ t, s, d }) => ({ t, s, d }));
    const reference = new Fuse(all, { keys: ["t", "s", "d"], threshold: 0.3 });
    let response;
    globalThis.self = { postMessage: message => { response = message; } };
    t.after(() => { delete globalThis.self; });
    await import(worker.href);
    self.onmessage({ data: { query: "", limit: all.length } });
    assert.deepEqual(response.matches, compact);
    for (const term of ["git", "github.com", "YouTube", "appstore", "π", "nadie123456"]) {
        const expected = reference.search(term, { limit: 51 });
        self.onmessage({ data: { query: `!${term}`, limit: 50 } });
        assert.deepEqual(response.matches, expected.slice(0, 50).map(({ refIndex }) => compact[refIndex]));
        assert.equal(response.hasMore, expected.length > 50);
    }
});
