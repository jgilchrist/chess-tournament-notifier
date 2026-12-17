use anyhow::anyhow;
use regex::Regex;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone, Deserialize)]
#[serde(try_from = "EngineEntry")]
pub struct EngineFilter {
    name: String,
    version_regex: Option<Regex>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum EngineEntry {
    Name(String),
    Versioned { name: String, version: String },
}

impl TryFrom<EngineEntry> for EngineFilter {
    type Error = anyhow::Error;

    fn try_from(entry: EngineEntry) -> Result<Self, Self::Error> {
        let (name, version_regex) = match entry {
            EngineEntry::Name(name) => (name, None),
            EngineEntry::Versioned { name, version } => {
                let regex = Regex::new(&version).map_err(|error| {
                    anyhow!("Invalid version regex for engine {name:?}: {error}")
                })?;
                (name, Some(regex))
            }
        };
        Ok(Self {
            name,
            version_regex,
        })
    }
}

impl EngineFilter {
    pub fn matches(&self, player: &str, matches_name: impl FnOnce(&str) -> bool) -> bool {
        let Some(regex) = &self.version_regex else {
            return matches_name(&self.name);
        };

        let player = player.trim();
        let Some((name, suffix)) = player.split_at_checked(self.name.len()) else {
            return false;
        };
        name.eq_ignore_ascii_case(&self.name)
            && suffix.starts_with(char::is_whitespace)
            && regex.is_match(suffix.trim_start())
    }

    fn key(&self) -> (&str, Option<&str>) {
        (&self.name, self.version_regex.as_ref().map(Regex::as_str))
    }
}

impl PartialEq for EngineFilter {
    fn eq(&self, other: &Self) -> bool {
        self.key() == other.key()
    }
}

impl Eq for EngineFilter {}

impl Hash for EngineFilter {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.key().hash(state);
    }
}

impl fmt::Display for EngineFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)?;
        if let Some(regex) = &self.version_regex {
            write!(f, " (version: {:?})", regex.as_str())?;
        }
        Ok(())
    }
}

pub type EngineSubscriptions = HashMap<EngineFilter, HashSet<String>>;

pub fn group_subscriptions(
    users: impl IntoIterator<Item = (String, Vec<EngineFilter>)>,
) -> EngineSubscriptions {
    let mut subscriptions = EngineSubscriptions::new();
    for (user, engines) in users {
        for engine in engines {
            subscriptions
                .entry(engine)
                .or_default()
                .insert(user.clone());
        }
    }
    subscriptions
}

pub fn subscriptions_summary(engines: &EngineSubscriptions) -> String {
    let mut lines: Vec<_> = engines
        .iter()
        .map(|(engine, users)| {
            let mut users: Vec<_> = users.iter().map(String::as_str).collect();
            users.sort_unstable();
            format!("{}: {}", engine, users.join(", "))
        })
        .collect();
    lines.sort_unstable();
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subscriptions_for_the_same_engine_can_use_different_versions() {
        let users: HashMap<String, Vec<EngineFilter>> = serde_json5::from_str(
            r#"{
                "all": ["Lynx"],
                "releases": [{name: "Lynx", version: "^v?2([.]|$)"}],
                "commit": [{name: "Lynx", version: "^54101d91$"}],
            }"#,
        )
        .unwrap();
        let subscriptions = group_subscriptions(users);
        let matching_users = |player: &str| {
            let player_name = player.split_whitespace().next().unwrap_or_default();
            subscriptions
                .iter()
                .filter(|(engine, _)| {
                    engine.matches(player, |name| player_name.eq_ignore_ascii_case(name))
                })
                .flat_map(|(_, users)| users.iter().map(String::as_str))
                .collect::<HashSet<_>>()
        };
        assert_eq!(
            matching_users("LYNX v2.1"),
            HashSet::from(["all", "releases"])
        );
        assert_eq!(
            matching_users("Lynx 54101d91"),
            HashSet::from(["all", "commit"])
        );
        assert_eq!(matching_users("Lynx 3"), HashSet::from(["all"]));
        assert_eq!(matching_users("Lynx"), HashSet::from(["all"]));
        assert!(matching_users("Lynx2 v2.1").is_empty());
    }

    #[test]
    fn invalid_version_regex_is_a_config_error() {
        let error =
            serde_json5::from_str::<EngineFilter>(r#"{name: "Lynx", version: "["}"#).unwrap_err();
        assert!(error
            .to_string()
            .contains(r#"Invalid version regex for engine "Lynx""#));
    }
}
