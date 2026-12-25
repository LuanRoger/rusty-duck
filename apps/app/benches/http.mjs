import assert from "node:assert/strict";
import { unstable_dev } from "wrangler";

const WARMUPS = 10;
const SAMPLES = 200;
const cases = [
    ["search", "rust tutorial", 307],
    ["search", "!yt rust", 307],
    ["suggest", "!git", 200],
    ["suggest", "rust tutorial", 200],
    ["suggest", "5 km to m", 200],
    ["suggest", "100000!", 200],
    ["search", "1+1", 200],
    ["search", "now in iso", 200],
    ["search", ":uuid", 200],
    ["search", ":uuid v4", 400],
    ["search", "1+1", 200, "HEAD"],
];

const worker = await unstable_dev(process.argv[2] ?? "build/index.js", {
    local: true,
    port: 0,
    persist: false,
    logLevel: "error",
    experimental: { disableExperimentalWarning: true, disableDevRegistry: true },
});

try {
    console.log("Request | p50 / p95 / p99 (ms)");
    for (const [route, q, status, method = "GET"] of cases) {
        const path = `/${route}?${new URLSearchParams({ q })}`;
        const times = [];
        for (let i = -WARMUPS; i < SAMPLES; i++) {
            const start = performance.now();
            const response = await worker.fetch(path, { method, redirect: "manual" });
            await response.arrayBuffer();
            assert.equal(response.status, status);
            if (i >= 0) times.push(performance.now() - start);
        }
        times.sort((a, b) => a - b);
        const percentiles = [0.5, 0.95, 0.99].map(p => times[Math.ceil(p * SAMPLES) - 1].toFixed(2));
        console.log(`${method} /${route} ${q} | ${percentiles.join(" / ")}`);
    }
} finally {
    await worker.stop();
}
