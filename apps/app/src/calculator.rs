use std::sync::atomic::{AtomicUsize, Ordering};

use fend_core::{Context, Interrupt, evaluate_preview_with_interrupt};

const MAX_BYTES: usize = 256;
const MAX_DEPTH: usize = 16;
// Cooperative only: the cost of work between Fend checks varies by operation.
const MAX_CHECKS: usize = 2048;

const CONSTANTS: &[&str] = &["pi", "π", "tau", "τ", "e", "phi"];
const FUNCTIONS: &[&str] = &[
    "sqrt", "cbrt", "sin", "cos", "tan", "asin", "acos", "atan", "ln", "log", "exp", "abs",
    "floor", "ceil", "round",
];
const RADICES: &[(&str, u32)] = &[("0x", 16), ("0b", 2), ("0o", 8)];
const BASE_NAMES: &[&str] = &[
    "hex",
    "hexadecimal",
    "bin",
    "binary",
    "oct",
    "octal",
    "dec",
    "decimal",
];
const BINARY_OPERATORS: &[char] = &['+', '-', '*', '/', '^', '×', '÷', '−'];
const CONVERSIONS: &[&str] = &["to", "in", "as"];
// Keep case significant (especially MB vs Mb). Fend validates dimensions.
#[rustfmt::skip]
const UNITS: &[&str] = &[
    // Length
    "m", "mm", "cm", "dm", "km", "µm", "nm", "mi", "mile", "miles", "meter", "meters", "metre",
    "metres", "ft", "foot", "feet", "inch", "inches", "yd", "yard", "yards",
    // Mass
    "g", "kg", "mg", "gram", "grams", "kilogram", "kilograms", "lb", "lbs", "pound", "pounds",
    "oz", "ounce", "ounces", "ton", "tons",
    // Time
    "s", "ms", "min", "h", "hr", "second", "seconds", "minute", "minutes",
    "hour", "hours", "day", "days", "week", "weeks", "year", "years",
    // Volume
    "L", "l", "ml", "mL", "liter", "liters", "litre", "litres", "gallon", "gallons", "gal",
    "cup", "cups", "pint", "pints",
    // Temperature and angles
    "°C", "°F", "C", "F", "K", "celsius", "fahrenheit", "kelvin", "deg", "rad", "degrees", "radians",
    // Storage
    "bit", "bits", "byte", "bytes", "b", "B", "kb", "kB", "KB", "Mb", "MB", "GB", "TB",
    "PB", "KiB", "MiB", "GiB", "TiB", "PiB",
    // Speed, frequency, force, energy, power, electricity and pressure
    "mph", "kph", "kmh", "Hz", "kHz", "MHz", "GHz", "N", "J", "kJ", "cal", "kcal", "W",
    "kW", "kWh", "V", "A", "Pa", "kPa", "bar", "psi",
];

// Interrupt requires Sync even when evaluating synchronously on one thread.
struct Budget(AtomicUsize);

impl Interrupt for Budget {
    fn should_interrupt(&self) -> bool {
        self.0
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_sub(1))
            .is_err()
    }
}

fn multiline(s: &str) -> bool {
    s.contains(['\r', '\n', '\u{85}', '\u{2028}', '\u{2029}'])
}

pub(crate) fn should_attempt(query: &str) -> bool {
    if query.len() > MAX_BYTES || multiline(query) {
        return false;
    }
    let q = query.trim();
    if q.is_empty() || q.starts_with(['!', ':', '/', '~']) || q.parse::<f64>().is_ok() {
        return false;
    }
    let mut candidate = Candidate {
        rest: q,
        has_operation: false,
    };
    candidate.expression(0).is_some() && candidate.rest.is_empty() && candidate.has_operation
}

// Fend accepts implicit multiplication and can complete missing parentheses.
// Consume only the supported subset, leaving precedence and evaluation to Fend.
struct Candidate<'a> {
    rest: &'a str,
    has_operation: bool,
}

impl Candidate<'_> {
    fn take(&mut self, token: &str) -> bool {
        let Some(tail) = self.rest.strip_prefix(token) else {
            return false;
        };
        self.rest = tail.trim_start();
        true
    }

    fn take_word(&mut self, allowed: &[&str]) -> bool {
        let end = self
            .rest
            .find(|c: char| !c.is_alphabetic() && c != '°')
            .unwrap_or(self.rest.len());
        let word = &self.rest[..end];
        allowed.contains(&word) && self.take(word)
    }

    fn expression(&mut self, depth: usize) -> Option<()> {
        if depth > MAX_DEPTH {
            return None;
        }
        loop {
            self.operand(depth)?;
            if self.take("%") {
                self.has_operation = true;
                if self.take_word(&["of"]) {
                    continue;
                }
            } else if self.take("!") {
                self.has_operation = true;
            }

            if self.take("->") || self.take_word(CONVERSIONS) {
                self.has_operation = true;
                return (self.take_word(UNITS) || self.take_word(BASE_NAMES)).then_some(());
            }
            let Some(tail) = self.rest.strip_prefix(BINARY_OPERATORS) else {
                return Some(());
            };
            self.has_operation = true;
            self.rest = tail.trim_start();
        }
    }

    fn operand(&mut self, depth: usize) -> Option<()> {
        if let Some(tail) = self.rest.strip_prefix(['-', '−']) {
            self.rest = tail.trim_start();
        }
        let function = self.take_word(FUNCTIONS);
        if self.take("(") {
            self.has_operation |= function;
            self.expression(depth + 1)?;
            self.take(")").then_some(())?;
        } else if function {
            return None;
        } else if !self.take_word(CONSTANTS) {
            self.number()?;
        }
        self.take_word(UNITS);
        Some(())
    }

    fn number(&mut self) -> Option<()> {
        for &(prefix, radix) in RADICES {
            if let Some(digits) = self.rest.strip_prefix(prefix) {
                self.rest = digits.trim_start_matches(|c: char| c.is_digit(radix));
                if self.rest == digits {
                    return None;
                }
                self.rest = self.rest.trim_start();
                self.has_operation = true;
                return Some(());
            }
        }
        let tail = self
            .rest
            .trim_start_matches(|c: char| c.is_ascii_digit() || c == '.');
        let number = &self.rest[..self.rest.len() - tail.len()];
        number.parse::<f64>().ok()?;
        self.rest = tail.trim_start();
        Some(())
    }
}

pub(crate) fn evaluate(query: &str) -> Option<String> {
    if !should_attempt(query) {
        return None;
    }
    let q = query.trim();
    let budget = Budget(AtomicUsize::new(MAX_CHECKS));
    let input = q.replace("->", " to ");
    let result = evaluate_preview_with_interrupt(&input, &Context::new(), &budget);
    let text = result.get_main_result();
    if budget.0.load(Ordering::Relaxed) == 0
        || text.trim().is_empty()
        || text.trim() == q
        || multiline(text)
        || text.len() > MAX_BYTES
    {
        return None;
    }
    Some(text.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn exhausted_budget_stays_interrupted() {
        let budget = Budget(AtomicUsize::new(1));
        assert!(!budget.should_interrupt());
        assert!(budget.should_interrupt());
        assert!(budget.should_interrupt());
    }
}
