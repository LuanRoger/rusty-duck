use std::sync::LazyLock;

use fst::Map;

use super::{DEFAULT_BANG_TRIGGER, QUERY_PLACEHOLDER, entry};
use crate::assets::{BANGS_FST_FILE, URLS_FILE};

pub(super) static BANGS_FST: LazyLock<Map<&'static [u8]>> =
    LazyLock::new(|| Map::new(BANGS_FST_FILE).expect("Was not possible to create FST map"));

pub fn get_bangs_fst(trigger: &str) -> Option<&'static str> {
    let (url, _) = lookup_entry(trigger)?;
    Some(url)
}

fn lookup_entry(trigger: &str) -> Option<(&'static str, usize)> {
    let packed = BANGS_FST.get(trigger)?;
    let offset = (packed >> entry::OFFSET_SHIFT) as usize;
    let length = (packed >> entry::LENGTH_SHIFT) as u16 as usize;
    let url = URLS_FILE.get(offset..offset.checked_add(length)?)?;
    Some((url, packed as u16 as usize))
}

type Destination = (&'static str, &'static str);
static DEFAULT_DESTINATION: LazyLock<Option<Destination>> =
    LazyLock::new(|| lookup_destination(DEFAULT_BANG_TRIGGER));

fn lookup_destination(trigger: &str) -> Option<Destination> {
    let (url, position) = lookup_entry(trigger)?;
    Some((
        url.get(..position)?,
        url.get(position + QUERY_PLACEHOLDER.len()..)?,
    ))
}

pub(super) fn destination(trigger: &str) -> Option<Destination> {
    if trigger == DEFAULT_BANG_TRIGGER {
        *DEFAULT_DESTINATION
    } else {
        lookup_destination(trigger)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_destinations_match_the_source_dataset() {
        #[derive(serde::Deserialize)]
        struct Bang {
            t: String,
            u: String,
        }

        let bangs: Vec<Bang> =
            serde_json::from_str(include_str!("../../../../data/bangs.json")).unwrap();
        assert_eq!(bangs.len(), BANGS_FST.len());
        for bang in bangs {
            assert_eq!(get_bangs_fst(&bang.t), Some(bang.u.as_str()), "{}", bang.t);
            assert_eq!(
                destination(&bang.t),
                bang.u.split_once(QUERY_PLACEHOLDER),
                "{}",
                bang.t
            );
        }
        assert!(destination("inexistente").is_none());
    }
}
