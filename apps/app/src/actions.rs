use uuid::Builder;

pub(crate) struct Command {
    pub name: &'static str,
    pub title: &'static str,
    description: &'static str,
    usage: &'static str,
    accepts: fn(&str) -> bool,
    pub execute: fn() -> Option<String>,
}

static COMMANDS: &[Command] = &[Command {
    name: ":uuid",
    title: "UUID v7",
    description: "Gerar UUID v7",
    usage: ":uuid",
    accepts: str::is_empty,
    execute: uuid_v7,
}];

// Use fallible entropy so unavailable Web Crypto produces a controlled 500.
fn uuid_v7() -> Option<String> {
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

pub(crate) enum Action<'a> {
    Valid(&'a Command),
    Invalid(&'a Command),
    Unknown(&'a str),
}

pub(crate) fn parse(query: &str) -> Action<'_> {
    let (name, args) = query.split_once(char::is_whitespace).unwrap_or((query, ""));
    match COMMANDS.iter().find(|cmd| cmd.name == name) {
        Some(cmd) if (cmd.accepts)(args.trim()) => Action::Valid(cmd),
        Some(cmd) => Action::Invalid(cmd),
        None => Action::Unknown(name),
    }
}

impl Action<'_> {
    pub fn suggestions(&self) -> (Vec<&'static str>, Vec<&'static str>) {
        COMMANDS
            .iter()
            .filter(|cmd| match self {
                Self::Unknown(prefix) => cmd.name.starts_with(prefix),
                Self::Valid(found) | Self::Invalid(found) => cmd.name == found.name,
            })
            .map(|cmd| (cmd.usage, cmd.description))
            .unzip()
    }

    pub fn usage(&self) -> String {
        match self {
            Self::Valid(cmd) | Self::Invalid(cmd) => format!("Usage: {}", cmd.usage),
            Self::Unknown(_) => format!(
                "Available commands: {}",
                COMMANDS
                    .iter()
                    .map(|cmd| cmd.usage)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resolver::{Input, Intent, Resolution, resolve};
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn execution_requires_a_valid_final_get() {
        static CALLS: AtomicUsize = AtomicUsize::new(0);
        let cmd = Command {
            execute: || {
                CALLS.fetch_add(1, Ordering::Relaxed);
                None
            },
            ..COMMANDS[0]
        };
        let valid = || Input::Action(Action::Valid(&cmd));
        assert_eq!(Action::Valid(&cmd).suggestions().0, [":uuid"]);
        assert!(matches!(
            resolve("", valid(), Intent::Head),
            Resolution::Inspect
        ));
        assert!(matches!(
            resolve("", valid(), Intent::Prefetch),
            Resolution::Skip
        ));
        assert!(matches!(
            resolve("", Input::Action(Action::Invalid(&cmd)), Intent::Get),
            Resolution::Usage(_)
        ));
        assert_eq!(CALLS.load(Ordering::Relaxed), 0);
        assert!(matches!(
            resolve("", valid(), Intent::Get),
            Resolution::Failed
        ));
        assert_eq!(CALLS.load(Ordering::Relaxed), 1);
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
}
