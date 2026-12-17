use crate::engine_filter::{
    group_subscriptions, subscriptions_summary, EngineFilter, EngineSubscriptions,
};
use anyhow::Result;
use reqwest::Url;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};

pub struct Config {
    pub config_url: Url,
    pub tcec_notify_webhook: String,
    pub alphabeta_notify_webhook: String,
    pub log_webhook: Option<String>,
}

#[derive(Debug, PartialEq)]
pub struct NotifyConfig {
    pub tcec_engines: EngineSubscriptions,
    pub alphabeta_engines: EngineSubscriptions,
}

impl NotifyConfig {
    pub fn engines_summary(&self) -> String {
        format!(
            "TCEC:\n{}\nAlphaBeta:\n{}",
            subscriptions_summary(&self.tcec_engines),
            subscriptions_summary(&self.alphabeta_engines)
        )
    }

    pub fn diff_summary(&self, new: &NotifyConfig) -> String {
        let mut lines = Vec::new();
        for (group, old, updated) in [
            ("TCEC", &self.tcec_engines, &new.tcec_engines),
            ("AlphaBeta", &self.alphabeta_engines, &new.alphabeta_engines),
        ] {
            let old = subscriptions_summary(old);
            let updated = subscriptions_summary(updated);
            let old_lines: HashSet<_> = old.lines().collect();
            let new_lines: HashSet<_> = updated.lines().collect();

            lines.extend(
                old_lines
                    .difference(&new_lines)
                    .map(|line| format!("-{group}: {line}")),
            );
            lines.extend(
                new_lines
                    .difference(&old_lines)
                    .map(|line| format!("+{group}: {line}")),
            );
        }
        lines.sort_unstable();

        if lines.is_empty() {
            "No changes".to_string()
        } else {
            lines.join("\n")
        }
    }
}

#[derive(Deserialize)]
struct ConfigFile {
    pub tcec_users: HashMap<String, Vec<EngineFilter>>,
    pub alphabeta_users: HashMap<String, Vec<EngineFilter>>,
}

pub fn get_config() -> Result<Config> {
    let config_url = std::env::var("TCEC_CONFIG_URL")?;
    let tcec_notify_webhook = std::env::var("TCEC_NOTIFY_WEBHOOK")?;
    let alphabeta_notify_webhook = std::env::var("ALPHABETA_NOTIFY_WEBHOOK")?;
    let log_webhook = std::env::var("LOG_WEBHOOK").ok();

    Ok(Config {
        config_url: Url::parse(&config_url)?,
        tcec_notify_webhook,
        alphabeta_notify_webhook,
        log_webhook,
    })
}

pub fn get_notify_config(config: &Config) -> Result<NotifyConfig> {
    let client = reqwest::blocking::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()?;

    let response = client
        .get(config.config_url.clone())
        .send()?
        .error_for_status()?;

    let config_file_contents = response.text()?;

    let config_file = serde_json5::from_str::<ConfigFile>(&config_file_contents)?;

    Ok(NotifyConfig {
        tcec_engines: group_subscriptions(config_file.tcec_users),
        alphabeta_engines: group_subscriptions(config_file.alphabeta_users),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alphabeta_version_changes_are_detected() {
        let engine = |version_regex| {
            serde_json5::from_str(&format!(r#"{{name: "Lynx", version: "{version_regex}"}}"#))
                .unwrap()
        };
        let config = |filter| NotifyConfig {
            tcec_engines: EngineSubscriptions::new(),
            alphabeta_engines: group_subscriptions([("123".to_owned(), vec![filter])]),
        };
        let old = config(engine("^1$"));
        let updated = config(engine("^2$"));
        assert_ne!(old, updated);
        let diff = old.diff_summary(&updated);
        assert!(diff.contains(r#"-AlphaBeta: Lynx (version: "^1$"): 123"#));
        assert!(diff.contains(r#"+AlphaBeta: Lynx (version: "^2$"): 123"#));
    }
}
