use super::vocabulary::{
    BASE_NAMES, BINARY_OPERATORS, CONSTANTS, CONVERSIONS, FUNCTIONS, RADICES, is_unit,
};
use super::{MAX_BYTES, multiline};

pub(super) const MAX_DEPTH: usize = 16;

pub(crate) fn should_attempt(query: &str) -> bool {
    if query.len() > MAX_BYTES {
        return false;
    }
    let mut candidate = Candidate {
        rest: query.trim(),
        has_operation: false,
    };
    candidate.expression(0).is_some()
        && candidate.rest.is_empty()
        && candidate.has_operation
        && !multiline(query)
}

struct Candidate<'a> {
    rest: &'a str,
    has_operation: bool,
}

impl<'a> Candidate<'a> {
    fn take(&mut self, token: &str) -> bool {
        let Some(tail) = self.rest.strip_prefix(token) else {
            return false;
        };
        self.rest = tail.trim_start();
        true
    }

    fn word(&self) -> &'a str {
        let end = self
            .rest
            .find(|c: char| !c.is_alphabetic() && c != '°')
            .unwrap_or(self.rest.len());
        &self.rest[..end]
    }

    fn take_word(&mut self, allowed: &[&str]) -> bool {
        let word = self.word();
        !word.is_empty() && allowed.contains(&word) && self.take(word)
    }

    fn take_unit(&mut self) -> bool {
        let word = self.word();
        !word.is_empty() && is_unit(word) && self.take(word)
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
                return (self.take_unit() || self.take_word(BASE_NAMES)).then_some(());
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
        match self.rest.as_bytes().first()? {
            b'0'..=b'9' | b'.' => self.number()?,
            b'(' => self.group(depth)?,
            _ => {
                let word = self.word();
                if CONSTANTS.contains(&word) {
                    self.take(word);
                } else if FUNCTIONS.contains(&word) {
                    self.take(word);
                    self.has_operation = true;
                    self.group(depth)?;
                } else {
                    return None;
                }
            }
        }
        self.take_unit();
        Some(())
    }

    fn group(&mut self, depth: usize) -> Option<()> {
        self.take("(").then_some(())?;
        self.expression(depth + 1)?;
        self.take(")").then_some(())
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
