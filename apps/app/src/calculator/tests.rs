use super::{evaluate, parser::MAX_DEPTH, should_attempt};

#[test]
fn candidates() {
    for q in [
        "cos(π)",
        "0xff",
        "0b11 + 1",
        "5 km -> m",
        "2 in cm",
        "12 as hex",
        ".5+2",
    ] {
        assert!(should_attempt(q), "{q}");
    }
    for q in [
        "",
        "pi",
        "1,000",
        "2+",
        "sqrt(625",
        "how to calculate 2+2",
        "rust 2+2 tutorial",
        "2+2 tutorial",
        "1+1 2",
        "2+2 # comment",
        ":uuid",
        " !g 2+2",
        "!inexistente",
        "rust 2024 edition",
        "https://example.com/v2",
        "example.com/v2",
        "192.168.0.1",
        "::1",
        "/tmp/2+2",
        "src/v2/file",
        "../2",
        "C:\\2+3",
        "42",
        "-3.14",
        "1e-3",
        "roll d6",
        "2d6+3",
        "2+2\n",
        "2\r+2",
        "π\u{2028}+2",
    ] {
        assert!(!should_attempt(q), "{q}");
    }
    assert!(!should_attempt(&format!("2+2{}", "π".repeat(127))));
    assert!(should_attempt(&format!("2+2{}", " ".repeat(253))));
    let nested = |depth| format!("{}1+1{}", "(".repeat(depth), ")".repeat(depth));
    assert!(should_attempt(&nested(MAX_DEPTH)));
    assert!(!should_attempt(&nested(MAX_DEPTH + 1)));
}

#[test]
fn calculations() {
    for (q, expected) in [
        ("  2+2 ", "4"),
        ("sqrt(625)", "25"),
        ("5 km to m", "5000 m"),
        ("100 km to miles", "approx. 62.1371192237 miles"),
        ("5 km -> m", "5000 m"),
        ("5 km in m", "5000 m"),
        ("0xff to decimal", "255"),
        ("12 as hex", "c"),
        ("32 °F to °C", "0 °C"),
        ("15% of 200", "30"),
        ("1 GiB to MB", "1073.741824 MB"),
        ("255 to hex", "ff"),
        ("sin(pi/2)", "1"),
        ("sqrt(2) * pi", "approx. 4.4428829382"),
    ] {
        assert_eq!(evaluate(q).as_deref(), Some(expected), "{q}");
    }
}

#[test]
fn rejects_invalid_and_stateful_inputs() {
    for q in [
        "1 m + 1 s",
        "1/0",
        "2+",
        "x = 2+2",
        "x=2; x+1",
        "x: x+1",
        "print(2+2)",
        "println 2+2",
        "roll 2d6+1",
        "sample 1+1",
        "2+2; 5+5",
        "10^10^10^10",
        "100000!",
        "2+2\n3+3",
        "!g 2+2",
        "42",
    ] {
        assert_eq!(evaluate(q), None, "{q}");
    }
    assert_eq!(evaluate("2+2").as_deref(), Some("4"));
    assert_eq!(evaluate("ans+1"), None);
}
