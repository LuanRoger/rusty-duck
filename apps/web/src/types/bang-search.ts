import type { SearchResults } from "./search";

export type Bang = { t: string; s: string; d: string };
export type BangSearchRequest = { query: string; limit: number };
export type BangSearchResponse = SearchResults<Bang> & { query: string };
