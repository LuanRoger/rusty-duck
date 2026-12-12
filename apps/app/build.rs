use std::{
    collections::HashMap,
    env,
    fs::{self, File},
    io::BufWriter,
    path::PathBuf,
};

use fst::MapBuilder;
use serde::Deserialize;

const BANGS_JSON_FILE: &str = "../../data/bangs.json";
const BANGS_FST_FILE: &str = "bangs.fst";
const URLS_BIN_FILE: &str = "urls.txt";

#[derive(Deserialize)]
pub struct Bang {
    t: String,
    u: String,
}

fn main() {
    println!("cargo:rerun-if-changed={BANGS_JSON_FILE}");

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
    let mut url_offsets = HashMap::new();

    for bang in &bangs {
        let bytes = bang.u.as_bytes();
        let length = bytes.len();

        assert!(length <= u16::MAX as usize);

        let offset = *url_offsets.entry(bang.u.as_str()).or_insert_with(|| {
            let offset = urls.len();
            urls.extend_from_slice(bytes);
            offset
        });

        let packed = (offset as u64) << 16 | length as u64;

        builder
            .insert(&bang.t, packed)
            .expect("Was not possible to insert into builder");
    }

    builder
        .finish()
        .expect("Was not possible to finish the builder");
    fs::write(urls_bin_out_dir, urls).expect("Was not possible to write URLs bin file");
}
