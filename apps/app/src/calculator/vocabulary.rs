pub(super) const CONSTANTS: &[&str] = &["pi", "π", "tau", "τ", "e", "phi"];
pub(super) const FUNCTIONS: &[&str] = &[
    "sqrt", "cbrt", "sin", "cos", "tan", "asin", "acos", "atan", "ln", "log", "exp", "abs",
    "floor", "ceil", "round",
];
pub(super) const RADICES: &[(&str, u32)] = &[("0x", 16), ("0b", 2), ("0o", 8)];
pub(super) const BASE_NAMES: &[&str] = &[
    "hex",
    "hexadecimal",
    "bin",
    "binary",
    "oct",
    "octal",
    "dec",
    "decimal",
];
pub(super) const BINARY_OPERATORS: &[char] = &['+', '-', '*', '/', '^', '×', '÷', '−'];
pub(super) const CONVERSIONS: &[&str] = &["to", "in", "as"];

#[rustfmt::skip]
const UNITS: &[&str] = &[
    "A", "B", "C", "F", "GB", "GHz", "GiB", "Hz", "J", "K",
    "KB", "KiB", "L", "MB", "MHz", "Mb", "MiB", "N", "PB", "Pa",
    "PiB", "TB", "TiB", "V", "W", "b", "bar", "bit", "bits", "byte",
    "bytes", "cal", "celsius", "cm", "cup", "cups", "day", "days", "deg", "degrees",
    "dm", "fahrenheit", "feet", "foot", "ft", "g", "gal", "gallon", "gallons", "gram",
    "grams", "h", "hour", "hours", "hr", "inch", "inches", "kB", "kHz", "kJ",
    "kPa", "kW", "kWh", "kb", "kcal", "kelvin", "kg", "kilogram", "kilograms", "km",
    "kmh", "kph", "l", "lb", "lbs", "liter", "liters", "litre", "litres", "m",
    "mL", "meter", "meters", "metre", "metres", "mg", "mi", "mile", "miles", "min",
    "minute", "minutes", "ml", "mm", "mph", "ms", "nm", "ounce", "ounces", "oz",
    "pint", "pints", "pound", "pounds", "psi", "rad", "radians", "s", "second", "seconds",
    "ton", "tons", "week", "weeks", "yard", "yards", "yd", "year", "years", "°C",
    "°F", "µm",
];

pub(super) fn is_unit(word: &str) -> bool {
    UNITS.binary_search(&word).is_ok()
}

#[test]
fn units_are_sorted_and_unique() {
    assert!(UNITS.windows(2).all(|pair| pair[0] < pair[1]));
}
