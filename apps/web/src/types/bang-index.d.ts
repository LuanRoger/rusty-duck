declare module "virtual:bang-index" {
    import type { FuseIndex, RecordEntryObject } from "fuse.js";

    const index: {
        keys: ReturnType<FuseIndex["toJSON"]>["keys"];
        records: { i: number; $: Record<number, RecordEntryObject> }[];
    };
    export default index;
}
