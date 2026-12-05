use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::HashSet,
    env,
    error::Error,
    fs, io,
    path::{Path, PathBuf},
};
use url::Url;

const DEFAULTS: &str = include_str!("../examples/config.json");

#[derive(Deserialize, Serialize, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Widget {
    Cpu,
    Memory,
    Disk,
    System,
    Battery,
    Links,
    Notes,
    Tasks,
    Swap,
    Gpu,
    Sensors,
    Network,
    Alerts,
    Actions,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum Theme {
    Dark,
    Light,
    System,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum Language {
    Es,
    En,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Link {
    name: String,
    url: String,
    #[serde(default)]
    group: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Config {
    title: String,
    language: Language,
    theme: Theme,
    pub accent: String,
    refresh_seconds: u16,
    pub widgets: Vec<Widget>,
    pub disks: Vec<PathBuf>,
    links: Vec<Link>,
}

impl Config {
    pub fn load(explicit: Option<&Path>) -> Result<Self, Box<dyn Error>> {
        let path = match explicit {
            Some(path) => path.to_owned(),
            None => {
                let root = env::var_os("XDG_CONFIG_HOME")
                    .filter(|root| Path::new(root).is_absolute())
                    .map(PathBuf::from)
                    .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
                    .ok_or("HOME is unset. Pass --config with an explicit path")?;
                root.join("personal-panel/config.json")
            }
        };
        match fs::read_to_string(&path) {
            Ok(raw) => {
                Self::parse(&raw).map_err(|error| format!("{}: {error}", path.display()).into())
            }
            Err(error) if explicit.is_none() && error.kind() == io::ErrorKind::NotFound => {
                Self::parse("{}")
            }
            Err(error) => Err(format!("{}: {error}", path.display()).into()),
        }
    }

    pub fn parse(raw: &str) -> Result<Self, Box<dyn Error>> {
        let mut values = serde_json::from_str::<serde_json::Map<String, Value>>(DEFAULTS)?;
        values.extend(serde_json::from_str::<serde_json::Map<String, Value>>(raw)?);
        let config: Self = serde_json::from_value(Value::Object(values))?;
        if config.title.trim().is_empty() {
            return Err("title cannot be empty".into());
        }
        let accent = config.accent.as_bytes();
        if accent.len() != 7 || accent[0] != b'#' || !accent[1..].iter().all(u8::is_ascii_hexdigit)
        {
            return Err("accent must use #RRGGBB".into());
        }
        if !(1..=300).contains(&config.refresh_seconds) {
            return Err("refreshSeconds must be between 1 and 300".into());
        }
        if config.widgets.iter().collect::<HashSet<_>>().len() != config.widgets.len() {
            return Err("widgets cannot contain duplicates".into());
        }
        if config.disks.iter().any(|disk| !disk.is_absolute()) {
            return Err("disks must contain absolute paths".into());
        }
        for link in &config.links {
            let address = Url::parse(&link.url)?;
            if link.name.trim().is_empty()
                || !matches!(address.scheme(), "http" | "https")
                || !address.has_host()
                || !address.username().is_empty()
                || address.password().is_some()
                || link
                    .url
                    .chars()
                    .any(|ch| ch.is_whitespace() || ch.is_control() || ch == '\\')
            {
                return Err(
                    "links require a name and a valid HTTP(S) URL without credentials".into(),
                );
            }
        }
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_config_preserves_defaults_and_accepts_empty_lists() {
        let config = Config::parse(r#"{"title":"Test","links":[],"disks":[]}"#).unwrap();
        assert_eq!(config.title, "Test");
        assert_eq!(config.refresh_seconds, 5);
        assert!(config.links.is_empty());
        assert!(config.disks.is_empty());
    }

    #[test]
    fn rejects_invalid_settings() {
        for raw in [
            r#"{"widgets":["cpu","cpu"]}"#,
            r#"{"title":null}"#,
            r#"{"language":"xx"}"#,
            r##"{"accent":"#000;"}"##,
            r#"{"refreshSeconds":0}"#,
            r#"{"disks":["tmp"]}"#,
            r#"{"typo":1}"#,
            r#"{"links":[{"name":"bad","url":"javascript:alert(1)"}]}"#,
        ] {
            assert!(Config::parse(raw).is_err(), "{raw}");
        }
    }
}
