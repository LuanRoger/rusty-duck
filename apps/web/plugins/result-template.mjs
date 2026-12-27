import { readFile } from "node:fs/promises";

const SLOTS = ["TITLE", "QUERY", "MESSAGE", "BEGIN_VALUE", "RESULT_KIND", "VALUE", "END_VALUE"];

export const validateResultTemplate = {
    name: "rusty-duck:result-template",
    hooks: {
        async "astro:build:done"({ dir }) {
            const template = await readFile(new URL("result/index.html", dir), "utf8");
            const markers = template.match(/%%[A-Z_]+%%/g) ?? [];
            const expected = SLOTS.map(slot => `%%${slot}%%`);
            if (markers.join() !== expected.join()) {
                throw new Error(`Expected result template slots ${expected.join(", ")} in order`);
            }
        },
    },
};
