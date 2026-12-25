import { readFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import Fuse from "fuse.js";

const SOURCE = fileURLToPath(new URL("../../../data/bangs.json", import.meta.url));
const MODULE = "virtual:bang-index";
const RESOLVED = `\0${MODULE}`;
const FIELDS = ["t", "s", "d"];

export function bangIndex() {
    return {
        name: "rusty-duck:bang-index",
        resolveId(id) {
            if (id === MODULE) return RESOLVED;
        },
        async load(id) {
            if (id !== RESOLVED) return;
            this.addWatchFile(SOURCE);
            const bangs = JSON.parse(await readFile(SOURCE, "utf8"));
            const index = Fuse.createIndex(FIELDS, bangs).toJSON();
            for (const { i, $ } of index.records) {
                for (const [position, field] of FIELDS.entries()) {
                    if (($[position]?.v ?? "") !== bangs[i][field]) {
                        this.error(`Unexpected Fuse index value for ${field} at bang ${i}`);
                    }
                }
            }
            const json = JSON.stringify(index);
            return `export default JSON.parse(${JSON.stringify(json)});`;
        },
    };
}
