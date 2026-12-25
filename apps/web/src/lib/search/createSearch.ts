import Fuse, { type FuseIndex, type IFuseOptions } from "fuse.js";
import type { SearchResults } from "../../types/search";

export function createSearch<T>(items: readonly T[], options: IFuseOptions<T>, index?: FuseIndex<T>) {
    const fuse = new Fuse(items, options, index);

    return (term: string, limit: number): SearchResults<T> => {
        const matches = term
            ? fuse.search(term, { limit: limit + 1 }).map(({ item }) => item)
            : items.slice(0, limit + 1);

        return {
            matches: matches.slice(0, limit),
            hasMore: matches.length > limit,
        };
    };
}
