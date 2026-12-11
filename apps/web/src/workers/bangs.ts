import data from "@data/bangs.json?raw";
import { BANG_PREFIX_REGEX, BANG_SEARCH_THRESHOLD } from "../lib/constants";
import { createSearch } from "../lib/search/createSearch";
import type { Bang, BangSearchRequest, BangSearchResponse } from "../ types/bang-search";

const bangs: Bang[] = JSON.parse(data);
const search = createSearch(bangs, {
    keys: ["t", "s", "d"],
    threshold: BANG_SEARCH_THRESHOLD,
});

self.onmessage = ({ data: { query, limit } }: MessageEvent<BangSearchRequest>) => {
    const term = query.trim().replace(BANG_PREFIX_REGEX, "");
    self.postMessage({ query, ...search(term, limit) } satisfies BangSearchResponse);
};
