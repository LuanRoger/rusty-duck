use std::{
    collections::HashMap,
    env,
    fs::{self, File},
    io::BufWriter,
    path::PathBuf,
};

use fst::MapBuilder;
use serde::Deserialize;

#[path = "src/bangs/entry.rs"]
mod bang_entry;
use bang_entry::{LENGTH_SHIFT, OFFSET_SHIFT, QUERY_PLACEHOLDER};

const BANGS_JSON_FILE: &str = "../../data/bangs.json";
const BANGS_FST_FILE: &str = "bangs.fst";
const URLS_BIN_FILE: &str = "urls.txt";

#[derive(Deserialize)]
pub struct Bang {
    t: String,
    u: String,
}

fn pack(offset: usize, url: &str) -> u64 {
    let offset = u32::try_from(offset).expect("Bang URL data exceeds 4 GiB");
    let length = u16::try_from(url.len()).expect("Bang URL exceeds 65535 bytes");
    let placeholder = url.find(QUERY_PLACEHOLDER).map_or(u16::MAX, |i| i as u16);
    (u64::from(offset) << OFFSET_SHIFT)
        | (u64::from(length) << LENGTH_SHIFT)
        | u64::from(placeholder)
}

fn main() {
    println!("cargo:rerun-if-changed={BANGS_JSON_FILE}");
    println!("cargo:rerun-if-changed=src/bangs/entry.rs");

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR needs to be available"));
    let bangs_json_raw = fs::read_to_string(BANGS_JSON_FILE)
        .unwrap_or_else(|err| panic!("Failed to read {BANGS_JSON_FILE}: {err}"));
    let mut bangs: Vec<Bang> =
        serde_json::from_str(&bangs_json_raw).expect("Was not possible to parse JSON bang file");

    bangs.sort_unstable_by(|x, y| x.t.cmp(&y.t));

    let bangs_fst_out_dir = out_dir.join(BANGS_FST_FILE);
    let urls_bin_out_dir = out_dir.join(URLS_BIN_FILE);
    let bangs_file = File::create(bangs_fst_out_dir).expect("Was not possible to create the file");
    let bangs_file_writer = BufWriter::new(bangs_file);

    let mut builder =
        MapBuilder::new(bangs_file_writer).expect("Was not possible to create the FST builder");
    let mut urls = Vec::new();
    let mut entries = HashMap::new();

    for bang in &bangs {
        assert!(
            !bang.t.is_empty() && !bang.t.contains(char::is_whitespace),
            "Invalid bang trigger: {:?}",
            bang.t
        );
        assert!(!bang.u.is_empty(), "Empty destination for !{}", bang.t);
        let packed = *entries.entry(bang.u.as_str()).or_insert_with(|| {
            let packed = pack(urls.len(), &bang.u);
            urls.extend_from_slice(bang.u.as_bytes());
            packed
        });

        builder
            .insert(&bang.t, packed)
            .expect("Was not possible to insert into builder");
    }

    builder
        .finish()
        .expect("Was not possible to finish the builder");
    fs::write(urls_bin_out_dir, urls).expect("Was not possible to write URLs bin file");
}
