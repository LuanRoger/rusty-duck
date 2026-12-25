import Fuse from "fuse.js";
import index from "virtual:bang-index";
import { BANG_PREFIX_REGEX, BANG_SEARCH_THRESHOLD } from "../lib/constants";
import { createSearch } from "../lib/search/createSearch";
import type { Bang, BangSearchRequest, BangSearchResponse } from "../types/bang-search";

const bangs: Bang[] = index.records.map(({ $ }) => ({
    t: $[0]?.v ?? "",
    s: $[1]?.v ?? "",
    d: $[2]?.v ?? "",
}));
const search = createSearch(
    bangs,
    { keys: index.keys.map(key => key.id), threshold: BANG_SEARCH_THRESHOLD },
    Fuse.parseIndex<Bang>(index),
);

self.onmessage = ({ data: { query, limit } }: MessageEvent<BangSearchRequest>) => {
    const term = query.trim().replace(BANG_PREFIX_REGEX, "");
    self.postMessage({ query, ...search(term, limit) } satisfies BangSearchResponse);
};
