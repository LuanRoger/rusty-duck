use uuid::Builder;

pub(super) fn uuid_v7() -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    let millis = worker::Date::now().as_millis();
    #[cfg(not(target_arch = "wasm32"))]
    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_millis() as u64;
    let mut random = [0; 10];
    getrandom::fill(&mut random).ok()?;
    Some(
        Builder::from_unix_timestamp_millis(millis, &random)
            .into_uuid()
            .to_string(),
    )
}

#[test]
fn distinct_rfc_uuid_v7() {
    let a = uuid_v7().unwrap();
    let id = uuid::Uuid::parse_str(&a).unwrap();
    assert_eq!(id.to_string(), a);
    assert_eq!(id.get_version_num(), 7);
    assert_eq!(id.get_variant(), uuid::Variant::RFC4122);
    assert_ne!(Some(a), uuid_v7());
}
