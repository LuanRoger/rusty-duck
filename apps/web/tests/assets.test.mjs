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
