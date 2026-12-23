//! The `.arz.toml` configuration (SPEC §3.1), parsed into typed values. Unknown keys are an
//! error that names the key, so a typo never passes silently.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::component::{PathPrefix, is_relative_path};
use crate::consumers::{CONTRACT_HINT, MIGRATIONS_HINT};
use crate::contract::spec_name;
use crate::version::{Version, VersionRule};

/// The configuration format this arz reads.
pub const VERSION: u32 = 1;

/// The name of the component arz uses when the configuration names none.
pub const DEFAULT_COMPONENT: &str = "default";

/// A valid configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Folder for facts and notes, relative to the repository root.
    pub output: String,
    /// Every audience a note may be written for.
    pub audiences: Vec<String>,
    /// The Backlog.md board, in this repository or another.
    pub board: Option<Board>,
    /// A git-cliff configuration in this repository.
    pub cliff: Option<String>,
    /// The ref whose commits count as pushed.
    pub pushed: Option<String>,
    /// The model of `arz write --engine api`.
    pub model: Option<String>,
    /// Extra writer instructions per audience, cleaned; added to the writer prompt after its
    /// rules, which come first (ARZ-46).
    pub instructions: BTreeMap<String, String>,
    /// Components by name.
    pub components: BTreeMap<String, Component>,
}

/// The longest writer instructions text an audience may have, in characters (ARZ-46).
pub const MAX_INSTRUCTIONS_CHARS: usize = 2000;

/// Where the Backlog.md board is (SPEC §3.1, §4.1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    /// The label of the repository that holds the board; `None` for this repository.
    pub repository: Option<String>,
    /// The board folder inside its repository.
    pub path: String,
}

/// One component of the configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Component {
    /// Its path prefix.
    pub path: PathPrefix,
    /// A glob for its release tags.
    pub tags: Option<String>,
    /// The audiences its notes are written for, a subset of the top-level list.
    pub audiences: Vec<String>,
    /// The `OpenAPI` files oasdiff compares, in the order written; empty when none is configured.
    /// Each has its own file stem, the spec name its contract changes carry.
    pub openapi: Vec<String>,
    /// A committed file of precomputed contract changes, read at the range's second end instead
    /// of comparing `OpenAPI` files (ARZ-45); never set together with `openapi`.
    pub contract_changes: Option<String>,
    /// Globs under which an added file is a migration.
    pub migrations: Vec<String>,
    /// Environments by name.
    pub environments: BTreeMap<String, Environment>,
    /// Path hints, in the order written.
    pub hints: Vec<Hint>,
    /// How `arz version` decides the next version: from commits (the default) or from the
    /// contract changes.
    pub version_rule: VersionRule,
    /// The version of the first release, when no release tag exists; 0.1.0 by default.
    pub initial_version: Version,
}

/// How an environment's anchor is found (SPEC §3.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Anchor {
    /// The newest deploy tag for the component and environment.
    DeployTag,
    /// An endpoint that reports the running commit.
    Endpoint {
        /// The URL that returns JSON.
        url: String,
        /// The JSON field holding the full commit id.
        field: String,
    },
    /// A deploy tag written when a store or beta build is uploaded.
    Build,
}

/// One environment of a component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Environment {
    /// Where its anchor comes from.
    pub anchor: Anchor,
}

/// A path hint (SPEC §3.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hint {
    /// Its name.
    pub name: String,
    /// Globs of the paths it watches.
    pub paths: Vec<String>,
    /// The action it asks for.
    pub action: String,
    /// The audiences it addresses; `None` is every audience.
    pub audiences: Option<Vec<String>>,
}

/// Why a configuration was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invalid(pub String);

impl Config {
    /// The configuration without a file: one component named `default` for the whole
    /// repository, and one audience, `engineering`.
    #[must_use]
    pub fn implicit() -> Self {
        Self {
            output: "release-notes".to_owned(),
            audiences: vec!["engineering".to_owned()],
            board: None,
            cliff: None,
            pushed: None,
            model: None,
            instructions: BTreeMap::new(),
            components: BTreeMap::from([(
                DEFAULT_COMPONENT.to_owned(),
                Component::whole(vec!["engineering".to_owned()]),
            )]),
        }
    }

    /// Parses and checks the text of a configuration file.
    ///
    /// # Errors
    ///
    /// TOML that does not parse, an unknown key, a missing or unsupported `version`, a name or
    /// path that breaks a rule of SPEC §3.1.
    ///
    /// ```
    /// use arz_core::Config;
    ///
    /// let config = Config::parse("version = 1\n[components.api]\npath = \"services/api\"\n").unwrap();
    /// assert_eq!(config.components["api"].path.as_str(), "services/api");
    /// let typo = Config::parse("version = 1\nouptut = \"x\"\n").unwrap_err();
    /// assert!(typo.0.contains("ouptut"));
    /// ```
    pub fn parse(text: &str) -> Result<Self, Invalid> {
        // The message names the line and column, never the line itself: a configuration can
        // hold a value that must not reach a log, such as a key put there by mistake.
        let file: File = toml::from_str(text).map_err(|error| Invalid(located(text, &error)))?;
        file.check()
    }

    /// The component to use: the one named, or the only one.
    ///
    /// # Errors
    ///
    /// A name the configuration lacks, or no name when there are several components; the message
    /// lists the names.
    pub fn component(&self, requested: Option<&str>) -> Result<(&str, &Component), Invalid> {
        let names = || {
            self.components
                .keys()
                .map(String::as_str)
                .collect::<Vec<_>>()
                .join(", ")
        };
        match requested {
            Some(name) => self
                .components
                .get_key_value(name)
                .map(|(name, component)| (name.as_str(), component))
                .ok_or_else(|| {
                    Invalid(format!(
                        "no component named {name:?}; the components are {}",
                        names()
                    ))
                }),
            None => match self.components.iter().collect::<Vec<_>>().as_slice() {
                [(name, component)] => Ok((name.as_str(), component)),
                _ => Err(Invalid(format!(
                    "the configuration has several components; choose one with --component ({})",
                    names()
                ))),
            },
        }
    }
}

impl Component {
    pub(crate) fn whole(audiences: Vec<String>) -> Self {
        Self {
            path: PathPrefix::whole_repository(),
            tags: None,
            audiences,
            openapi: Vec::new(),
            contract_changes: None,
            migrations: Vec::new(),
            environments: BTreeMap::new(),
            hints: Vec::new(),
            version_rule: VersionRule::default(),
            initial_version: Version::default_initial(),
        }
    }
}

/// A TOML error as "TOML parse error at line L, column C (at key): message". It names the key
/// of that line, never its value and never a line without a key, and a string value serde would
/// quote is left out.
fn located(text: &str, error: &toml::de::Error) -> String {
    let message = error.message().trim_end();
    let message = message
        .strip_prefix("invalid type: string ")
        .and_then(|rest| rest.rsplit_once(", expected "))
        .map_or_else(
            || message.to_owned(),
            |(_, expected)| format!("invalid type: a string, expected {expected}"),
        );
    error.span().map_or_else(
        || format!("TOML parse error: {message}"),
        |span| {
            let before = text.get(..span.start).unwrap_or(text);
            let line = before.matches('\n').count() + 1;
            let column = before
                .rsplit_once('\n')
                .map_or(before, |(_, last)| last)
                .chars()
                .count()
                + 1;
            let source = text.lines().nth(line - 1).unwrap_or_default();
            let key: String = source
                .split_once('=')
                .map_or("", |(key, _)| key)
                .trim()
                .chars()
                .take(80)
                .collect();
            let at = if key.is_empty() {
                String::new()
            } else {
                format!(" (at {})", crate::untrusted_text(key.as_bytes()))
            };
            format!("TOML parse error at line {line}, column {column}{at}: {message}")
        },
    )
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    version: u32,
    output: Option<String>,
    audiences: Option<Vec<String>>,
    board: Option<BoardFile>,
    cliff: Option<String>,
    pushed: Option<String>,
    model: Option<String>,
    #[serde(default)]
    instructions: BTreeMap<String, String>,
    #[serde(default)]
    components: BTreeMap<String, ComponentFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BoardFile {
    repository: Option<String>,
    path: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ComponentFile {
    #[serde(default)]
    path: String,
    tags: Option<String>,
    audiences: Option<Vec<String>>,
    openapi: Option<OneOrMany>,
    contract_changes: Option<String>,
    #[serde(default)]
    migrations: Vec<String>,
    #[serde(default)]
    environments: BTreeMap<String, EnvironmentFile>,
    #[serde(default)]
    hints: Vec<HintFile>,
    version_rule: Option<String>,
    initial_version: Option<String>,
}

/// A value written as one string or as a list of strings.
#[derive(Deserialize)]
#[serde(untagged)]
enum OneOrMany {
    One(String),
    Many(Vec<String>),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EnvironmentFile {
    anchor: Option<String>,
    url: Option<String>,
    field: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct HintFile {
    name: String,
    paths: Vec<String>,
    action: String,
    audiences: Option<Vec<String>>,
}

impl File {
    fn check(self) -> Result<Config, Invalid> {
        if self.version != VERSION {
            return Err(Invalid(format!(
                "configuration version {} is not supported; this arz reads version {VERSION}",
                self.version
            )));
        }
        let output = self.output.unwrap_or_else(|| "release-notes".to_owned());
        path("output", &output)?;
        let audiences = self
            .audiences
            .unwrap_or_else(|| vec!["engineering".to_owned()]);
        audiences.iter().try_for_each(|a| name("audience", a))?;
        let board = self
            .board
            .map(|board| {
                board
                    .repository
                    .iter()
                    .try_for_each(|repository| name("board repository", repository))?;
                path("board.path", &board.path)?;
                Ok::<_, Invalid>(Board {
                    repository: board.repository,
                    path: board.path,
                })
            })
            .transpose()?;
        self.cliff
            .iter()
            .try_for_each(|cliff| path("cliff", cliff))?;
        self.pushed
            .iter()
            .try_for_each(|pushed| pushed_ref(pushed))?;
        let instructions = self
            .instructions
            .into_iter()
            .map(|(audience, text)| {
                if !audiences.contains(&audience) {
                    return Err(Invalid(format!(
                        "instructions.{:?} is not one of the audiences: {}",
                        crate::clean(&audience),
                        audiences.join(", ")
                    )));
                }
                // A CRLF checkout keeps \r inside a multi-line string; the prompt must not
                // depend on it.
                let text = text.replace("\r\n", "\n");
                let text = text.trim();
                if text.is_empty() || text.chars().count() > MAX_INSTRUCTIONS_CHARS {
                    return Err(Invalid(format!(
                        "instructions.{audience} must hold 1 to {MAX_INSTRUCTIONS_CHARS} characters"
                    )));
                }
                Ok((audience, crate::clean(text)))
            })
            .collect::<Result<BTreeMap<_, _>, Invalid>>()?;
        let components = if self.components.is_empty() {
            BTreeMap::from([(
                DEFAULT_COMPONENT.to_owned(),
                Component::whole(audiences.clone()),
            )])
        } else {
            self.components
                .into_iter()
                .map(|(component_name, file)| {
                    name("component", &component_name)?;
                    let checked = file.check(&component_name, &audiences)?;
                    Ok((component_name, checked))
                })
                .collect::<Result<_, Invalid>>()?
        };
        Ok(Config {
            output,
            audiences,
            board,
            cliff: self.cliff,
            pushed: self.pushed,
            model: self.model,
            instructions,
            components,
        })
    }
}

impl ComponentFile {
    fn check(self, component: &str, all_audiences: &[String]) -> Result<Component, Invalid> {
        let audiences = self.audiences.unwrap_or_else(|| all_audiences.to_vec());
        audiences.iter().try_for_each(|audience| {
            listed(
                component,
                audience,
                all_audiences,
                "the top-level audiences",
            )
        })?;
        let prefix = PathPrefix::parse(&self.path).ok_or_else(|| {
            Invalid(format!(
                "components.{component}.path {:?} must be relative to the repository root, use /, and not leave it",
                self.path
            ))
        })?;
        let openapi = openapi_files(component, self.openapi)?;
        let changes_key = format!("components.{component}.contract_changes");
        if let Some(file) = &self.contract_changes {
            path(&changes_key, file)?;
            if !openapi.is_empty() {
                return Err(Invalid(format!(
                    "components.{component}.openapi and {changes_key} both name where contract changes come from; keep one"
                )));
            }
        }
        self.migrations
            .iter()
            .try_for_each(|glob| path(&format!("components.{component}.migrations"), glob))?;
        let environments = self
            .environments
            .into_iter()
            .map(|(environment, file)| {
                name("environment", &environment)?;
                let anchor = file.check(component, &environment)?;
                Ok((environment, Environment { anchor }))
            })
            .collect::<Result<_, Invalid>>()?;
        let hints = self
            .hints
            .into_iter()
            .map(|hint| {
                name("hint", &hint.name)?;
                if [CONTRACT_HINT, MIGRATIONS_HINT].contains(&hint.name.as_str()) {
                    return Err(Invalid(format!(
                        "components.{component}.hints: the name {:?} is the implicit hint for {}, which needs no configuration; choose another name",
                        hint.name,
                        if hint.name == CONTRACT_HINT { "a breaking contract change" } else { "an added migration" }
                    )));
                }
                hint.paths
                    .iter()
                    .try_for_each(|glob| path(&format!("hint {}", hint.name), glob))?;
                hint.audiences.iter().flatten().try_for_each(|audience| {
                    listed(component, audience, &audiences, "the component's audiences")
                })?;
                Ok(Hint {
                    name: hint.name,
                    paths: hint.paths,
                    action: hint.action,
                    audiences: hint.audiences,
                })
            })
            .collect::<Result<Vec<Hint>, Invalid>>()?;
        if let Some(twice) = hints
            .iter()
            .enumerate()
            .find(|(at, hint)| {
                hints
                    .iter()
                    .take(*at)
                    .any(|earlier| earlier.name == hint.name)
            })
            .map(|(_, hint)| hint.name.clone())
        {
            return Err(Invalid(format!(
                "components.{component}.hints: two hints are named {twice:?}"
            )));
        }
        let (version_rule, initial_version) = version_keys(
            component,
            self.version_rule.as_deref(),
            self.initial_version.as_deref(),
            !openapi.is_empty() || self.contract_changes.is_some(),
        )?;
        Ok(Component {
            path: prefix,
            tags: self.tags,
            audiences,
            openapi,
            contract_changes: self.contract_changes,
            migrations: self.migrations,
            environments,
            hints,
            version_rule,
            initial_version,
        })
    }
}

impl EnvironmentFile {
    fn check(self, component: &str, environment: &str) -> Result<Anchor, Invalid> {
        let at = format!("components.{component}.environments.{environment}");
        match (
            self.anchor.as_deref().unwrap_or("deploy-tag"),
            self.url,
            self.field,
        ) {
            ("deploy-tag", None, None) => Ok(Anchor::DeployTag),
            ("build", None, None) => Ok(Anchor::Build),
            ("endpoint", Some(url), Some(field)) => Ok(Anchor::Endpoint { url, field }),
            ("endpoint", _, _) => Err(Invalid(format!(
                "{at}: an endpoint anchor needs url and field"
            ))),
            ("deploy-tag" | "build", _, _) => Err(Invalid(format!(
                "{at}: url and field belong to an endpoint anchor only"
            ))),
            (other, _, _) => Err(Invalid(format!(
                "{at}: anchor {other:?} is not one of deploy-tag, endpoint, build"
            ))),
        }
    }
}

/// Names appear in tag names and file paths: `[a-z0-9][a-z0-9-]*`.
/// A `pushed` ref must name one ref the same way on every machine: not empty, no `@{…}` (a
/// reflog entry, a date or `@{upstream}`), and no control or format character.
fn pushed_ref(text: &str) -> Result<(), Invalid> {
    let unsafe_character = crate::text::clean(text) != text;
    if text.trim().is_empty() || text.contains("@{") || unsafe_character {
        Err(Invalid(format!(
            "pushed {:?} must name one ref, such as \"refs/remotes/origin/main\", without @{{…}}",
            crate::text::clean(text)
        )))
    } else {
        Ok(())
    }
}

/// The `OpenAPI` files of a component: one path or a list of at least one, each a valid path,
/// written once and with its own file stem, so each spec name is unambiguous (ARZ-28).
fn openapi_files(component: &str, value: Option<OneOrMany>) -> Result<Vec<String>, Invalid> {
    let key = format!("components.{component}.openapi");
    let files = match value {
        None => return Ok(Vec::new()),
        Some(OneOrMany::One(file)) => vec![file],
        Some(OneOrMany::Many(files)) if files.is_empty() => {
            return Err(Invalid(format!(
                "{key} is an empty list; name at least one OpenAPI file, or leave the key out"
            )));
        }
        Some(OneOrMany::Many(files)) => files,
    };
    files.iter().try_for_each(|file| path(&key, file))?;
    let twice = files.iter().enumerate().find_map(|(at, file)| {
        files.iter().take(at).find_map(|earlier| {
            if earlier == file {
                Some(format!("{key} names {file} twice"))
            } else if spec_name(earlier) == spec_name(file) {
                Some(format!(
                    "{key} names {earlier} and {file}, which share the spec name {:?} (the file stem); rename one",
                    spec_name(file)
                ))
            } else {
                None
            }
        })
    });
    match twice {
        Some(message) => Err(Invalid(message)),
        None => Ok(files),
    }
}

/// `version_rule` and `initial_version` of a component (SPEC §3.1): the rule is `semver` or
/// `contract`, the contract rule needs an `OpenAPI` file or a contract changes file to read, and
/// the initial version is a
/// plain MAJOR.MINOR.PATCH.
fn version_keys(
    component: &str,
    rule: Option<&str>,
    initial: Option<&str>,
    has_contract: bool,
) -> Result<(VersionRule, Version), Invalid> {
    let key = |name: &str| format!("components.{component}.{name}");
    let rule = match rule {
        None => VersionRule::default(),
        Some(text) => VersionRule::parse(text).ok_or_else(|| {
            Invalid(format!(
                "{} {:?} is not one of semver, contract",
                key("version_rule"),
                crate::clean(text)
            ))
        })?,
    };
    if rule == VersionRule::Contract && !has_contract {
        return Err(Invalid(format!(
            "{} is \"contract\", which decides from the contract changes, so {} or {} must name a file",
            key("version_rule"),
            key("openapi"),
            key("contract_changes")
        )));
    }
    let initial = match initial {
        None => Version::default_initial(),
        Some(text) => Version::parse(text)
            .map_err(|invalid| Invalid(format!("{}: {}", key("initial_version"), invalid.0)))?,
    };
    Ok((rule, initial))
}

fn name(kind: &str, text: &str) -> Result<(), Invalid> {
    let valid = text
        .chars()
        .next()
        .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    valid.then_some(()).ok_or_else(|| {
        Invalid(format!(
            "{kind} name {text:?} must match [a-z0-9][a-z0-9-]*"
        ))
    })
}

fn listed(component: &str, audience: &str, among: &[String], list: &str) -> Result<(), Invalid> {
    among
        .iter()
        .any(|known| known == audience)
        .then_some(())
        .ok_or_else(|| {
            Invalid(format!(
                "components.{component}: audience {audience:?} is not among {list} ({})",
                among.join(", ")
            ))
        })
}

fn path(key: &str, text: &str) -> Result<(), Invalid> {
    is_relative_path(text).then_some(()).ok_or_else(|| {
        Invalid(format!(
            "{key} {text:?} must be relative to the repository root, use /, and not leave it"
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::{Anchor, Config, DEFAULT_COMPONENT};
    use crate::version::VersionRule;

    // ARZ-13: a configuration error never repeats a value, so a key put there by mistake stays
    // out of logs.
    #[test]
    fn a_configuration_error_names_the_key_and_never_the_value() {
        for text in [
            "version = 1\napi_key = \"sk-ant-secret-value\"\n",
            "version = \"sk-ant-secret-value\"\n",
            "version = 1\nsk-ant-secret-value\n",
        ] {
            let error = Config::parse(text).unwrap_err();
            assert!(
                !error.0.contains("sk-ant-secret-value"),
                "{text:?}: {}",
                error.0
            );
            assert!(error.0.contains("line "), "{}", error.0);
        }
        let error = Config::parse("version = 1\napi_key = \"x\"\n").unwrap_err();
        assert!(
            error
                .0
                .starts_with("TOML parse error at line 2, column 1 (at api_key): "),
            "{}",
            error.0
        );
    }

    #[test]
    fn a_pushed_ref_must_name_one_ref_the_same_way_everywhere() {
        for pushed in [
            "",
            "  ",
            "main@{upstream}",
            "refs/heads/main@{1.day.ago}",
            "a\u{202E}b",
        ] {
            let text = format!("version = 1\npushed = {pushed:?}\n");
            let error = Config::parse(&text).unwrap_err();
            assert!(error.0.contains("pushed"), "{pushed:?}: {}", error.0);
        }
        let config = Config::parse("version = 1\npushed = \"refs/remotes/origin/main\"\n").unwrap();
        assert_eq!(config.pushed.as_deref(), Some("refs/remotes/origin/main"));
    }

    const SPEC_EXAMPLE: &str = r#"
version = 1
output = "release-notes"
audiences = ["engineering", "stakeholders", "operations", "integrators"]
board = { path = "backlog" }
cliff = "cliff.toml"
pushed = "refs/remotes/origin/main"
model = "claude-sonnet-5-5"

[components.api]
path = "services/api"
tags = "api-v*"
audiences = ["engineering", "stakeholders", "operations", "integrators"]
openapi = ["services/api/openapi.yaml", "services/api/admin.json"]
migrations = ["services/api/migrations/**"]

[components.api.environments.production]
anchor = "deploy-tag"

[components.api.environments.staging]
anchor = "endpoint"
url = "https://staging.example.test/version"
field = "commit"

[[components.api.hints]]
name = "config-keys"
paths = ["services/api/config/*.toml"]
action = "Add the new configuration keys before deploying."
audiences = ["operations"]

[components.mobile]
path = "apps/mobile"
tags = "mobile-v*"
audiences = ["engineering", "stakeholders"]

[components.mobile.environments.beta]
anchor = "build"
"#;

    #[test]
    fn the_spec_example_parses() {
        let config = Config::parse(SPEC_EXAMPLE).unwrap();
        assert_eq!(config.components.len(), 2);
        let api = &config.components["api"];
        assert_eq!(
            api.openapi,
            ["services/api/openapi.yaml", "services/api/admin.json"]
        );
        assert_eq!(api.hints[0].name, "config-keys");
        assert!(matches!(
            api.environments["staging"].anchor,
            Anchor::Endpoint { .. }
        ));
        assert_eq!(
            config.components["mobile"].environments["beta"].anchor,
            Anchor::Build
        );
        assert_eq!(
            config.components["mobile"].audiences,
            ["engineering", "stakeholders"]
        );
        assert_eq!(config.board.as_ref().unwrap().path, "backlog");
    }

    #[test]
    fn a_hub_board_and_inherited_audiences() {
        let config = Config::parse(
            "version = 1\naudiences = [\"engineering\", \"operations\"]\nboard = { repository = \"hub\", path = \"backlog\" }\n[components.web]\n",
        )
        .unwrap();
        assert_eq!(config.board.unwrap().repository.as_deref(), Some("hub"));
        assert_eq!(
            config.components["web"].audiences,
            ["engineering", "operations"]
        );
    }

    #[test]
    fn no_file_and_a_file_without_components_both_give_the_default_component() {
        for config in [Config::implicit(), Config::parse("version = 1\n").unwrap()] {
            let (name, component) = config.component(None).unwrap();
            assert_eq!(name, DEFAULT_COMPONENT);
            assert!(component.path.is_whole_repository());
            assert_eq!(config.audiences, ["engineering"]);
            assert_eq!(config.output, "release-notes");
        }
    }

    // ARZ-46 AC #1: instructions are optional per configured audience, bounded and cleaned.
    #[test]
    fn instructions_are_per_configured_audience() {
        let read = Config::parse(
            "version = 1\naudiences = [\"engineering\", \"integrators\"]\n[instructions]\nintegrators = \"\"\"\nPlain sentences for app developers.\nSay what the app must do.\n\"\"\"\n",
        )
        .unwrap();
        assert_eq!(
            read.instructions.get("integrators").map(String::as_str),
            Some("Plain sentences for app developers.\nSay what the app must do.")
        );
        assert_eq!(read.instructions.get("engineering"), None);
        let crlf = Config::parse(
            "version = 1\r\n[instructions]\r\nengineering = \"\"\"\r\nOne.\r\nTwo.\r\n\"\"\"\r\n",
        )
        .unwrap();
        assert_eq!(
            crlf.instructions.get("engineering").map(String::as_str),
            Some("One.\nTwo.")
        );
        let long = "x".repeat(super::MAX_INSTRUCTIONS_CHARS + 1);
        for (text, expected) in [
            (
                "version = 1\n[instructions]\nstakeholders = \"x\"\n".to_owned(),
                "instructions.\"stakeholders\" is not one of the audiences: engineering",
            ),
            (
                "version = 1\n[instructions]\n\"x\\n::error title=arz::forged\" = \"y\"\n"
                    .to_owned(),
                "instructions.\"x\\n::error title=arz::forged\" is not one of",
            ),
            (
                "version = 1\n[instructions]\nengineering = \"  \"\n".to_owned(),
                "must hold 1 to 2000 characters",
            ),
            (
                format!("version = 1\n[instructions]\nengineering = \"{long}\"\n"),
                "must hold 1 to 2000 characters",
            ),
        ] {
            let error = Config::parse(&text).unwrap_err().0;
            assert!(error.contains(expected), "{expected} in {error}");
        }
    }

    // ARZ-45 AC #1: a component may name a committed contract changes file instead of OpenAPI
    // files, and the contract rule accepts it.
    #[test]
    fn contract_changes_names_one_committed_file() {
        let read = Config::parse(
            "version = 1\n[components.api]\ncontract_changes = \"api/contract-changes.json\"\nversion_rule = \"contract\"\n",
        )
        .unwrap();
        assert_eq!(
            read.components["api"].contract_changes.as_deref(),
            Some("api/contract-changes.json")
        );
        assert_eq!(read.components["api"].openapi, Vec::<String>::new());
        for (text, expected) in [
            (
                "version = 1\n[components.api]\nopenapi = \"api/openapi.yaml\"\ncontract_changes = \"api/c.json\"\n",
                "keep one",
            ),
            (
                "version = 1\n[components.api]\ncontract_changes = \"../c.json\"\n",
                "must be relative",
            ),
            (
                "version = 1\n[components.api]\ncontract_changes = [\"c.json\"]\n",
                "contract_changes",
            ),
            (
                "version = 1\n[components.api]\nversion_rule = \"contract\"\n",
                "openapi or components.api.contract_changes must name a file",
            ),
        ] {
            let error = Config::parse(text).unwrap_err().0;
            assert!(error.contains(expected), "{expected} in {error}");
        }
    }

    // ARZ-28 AC #1: openapi takes a string or a list, and a list of one is the string.
    #[test]
    fn openapi_takes_a_string_or_a_list() {
        let one = Config::parse("version = 1\n[components.api]\nopenapi = \"api/openapi.yaml\"\n")
            .unwrap();
        let list =
            Config::parse("version = 1\n[components.api]\nopenapi = [\"api/openapi.yaml\"]\n")
                .unwrap();
        assert_eq!(one, list);
        assert_eq!(one.components["api"].openapi, ["api/openapi.yaml"]);
        let two = Config::parse(
            "version = 1\n[components.api]\nopenapi = [\"api/openapi.yaml\", \"api/admin.json\"]\n",
        )
        .unwrap();
        assert_eq!(
            two.components["api"].openapi,
            ["api/openapi.yaml", "api/admin.json"]
        );
        let none = Config::parse("version = 1\n[components.api]\n").unwrap();
        assert_eq!(none.components["api"].openapi, Vec::<String>::new());
    }

    #[test]
    fn unknown_keys_are_named_at_every_level() {
        for (text, key) in [
            ("version = 1\nouptut = \"x\"\n", "ouptut"),
            ("version = 1\n[components.api]\npaht = \"x\"\n", "paht"),
            (
                "version = 1\n[components.api.environments.prod]\nanchr = \"build\"\n",
                "anchr",
            ),
        ] {
            let error = Config::parse(text).unwrap_err();
            assert!(error.0.contains(key), "{key}: {}", error.0);
        }
    }

    #[test]
    fn rule_breaking_values_are_refused() {
        for text in [
            "",
            "version = 2\n",
            "version = 1\noutput = \"/abs\"\n",
            "version = 1\ncliff = \"../cliff.toml\"\n",
            "version = 1\n[components.Api]\n",
            "version = 1\n[components.api]\npath = \"a/\"\n",
            "version = 1\n[components.api.environments.prod]\nanchor = \"endpoint\"\n",
            "version = 1\n[components.api.environments.prod]\nanchor = \"ftp\"\n",
            "version = 1\naudiences = [\"Customers\"]\n",
            "version = 1\nboard = \"backlog\"\n",
            "version = 1\nboard = { repository = \"Hub\", path = \"backlog\" }\n",
            "version = 1\n[components.app]\naudiences = [\"integrators\"]\n",
            "version = 1\n[components.app]\naudiences = [\"engineering\"]\n[[components.app.hints]]\nname = \"x\"\npaths = [\"a\"]\naction = \"y\"\naudiences = [\"operations\"]\n",
            // openapi: at least one file, each once, each with its own file stem (ARZ-28).
            "version = 1\n[components.app]\nopenapi = []\n",
            "version = 1\n[components.app]\nopenapi = [\"api/a.yaml\", \"api/a.yaml\"]\n",
            "version = 1\n[components.app]\nopenapi = [\"v1/openapi.yaml\", \"v2/openapi.json\"]\n",
            "version = 1\n[components.app]\nopenapi = [\"../a.yaml\"]\n",
            "version = 1\n[components.app]\nopenapi = 3\n",
            // The implicit hints' names are reserved, and a hint name is used once (SPEC §3.2).
            "version = 1\n[components.app]\n[[components.app.hints]]\nname = \"contract\"\npaths = [\"a\"]\naction = \"y\"\n",
            "version = 1\n[components.app]\n[[components.app.hints]]\nname = \"migrations\"\npaths = [\"a\"]\naction = \"y\"\n",
            "version = 1\n[components.app]\n[[components.app.hints]]\nname = \"x\"\npaths = [\"a\"]\naction = \"y\"\n[[components.app.hints]]\nname = \"x\"\npaths = [\"b\"]\naction = \"z\"\n",
        ] {
            assert!(Config::parse(text).is_err(), "{text:?}");
        }
    }

    #[test]
    fn several_components_need_a_name() {
        let config = Config::parse(SPEC_EXAMPLE).unwrap();
        let missing = config.component(None).unwrap_err();
        assert!(missing.0.contains("api, mobile"), "{}", missing.0);
        assert!(config.component(Some("web")).is_err());
        assert_eq!(config.component(Some("mobile")).unwrap().0, "mobile");
    }

    // ARZ-29 AC #3, #4: each component sets the rule that picks its next version and the
    // version of its first release; they default to semver and 0.1.0.
    #[test]
    fn a_component_chooses_its_version_rule_and_initial_version() {
        let config = Config::parse(
            "version = 1\n[components.api]\nopenapi = \"api/openapi.yaml\"\nversion_rule = \"contract\"\ninitial_version = \"1.0.0\"\n[components.app]\n[components.lib]\nversion_rule = \"semver\"\n",
        )
        .unwrap();
        let api = &config.components["api"];
        assert_eq!(api.version_rule, VersionRule::Contract);
        assert_eq!(api.initial_version.to_string(), "1.0.0");
        for name in ["app", "lib"] {
            let component = &config.components[name];
            assert_eq!(component.version_rule, VersionRule::Semver, "{name}");
            assert_eq!(component.initial_version.to_string(), "0.1.0", "{name}");
        }
        let implicit = Config::implicit();
        let (_, whole) = implicit.component(None).unwrap();
        assert_eq!(whole.version_rule, VersionRule::Semver);
        assert_eq!(whole.initial_version.to_string(), "0.1.0");
    }

    #[test]
    fn the_version_keys_refuse_what_they_cannot_use_and_name_the_key() {
        for (text, key) in [
            (
                "version = 1\n[components.api]\nversion_rule = \"calendar\"\n",
                "version_rule",
            ),
            (
                "version = 1\n[components.api]\nversion_rule = \"Semver\"\n",
                "version_rule",
            ),
            (
                "version = 1\n[components.api]\nversion_rule = 2\n",
                "version_rule",
            ),
            // The contract rule reads the OpenAPI changes, so it needs a file to read.
            (
                "version = 1\n[components.api]\nversion_rule = \"contract\"\n",
                "components.api.openapi",
            ),
            (
                "version = 1\n[components.api]\ninitial_version = \"1.0\"\n",
                "initial_version",
            ),
            (
                "version = 1\n[components.api]\ninitial_version = \"v1.0.0\"\n",
                "initial_version",
            ),
            (
                "version = 1\n[components.api]\ninitial_version = \"01.0.0\"\n",
                "initial_version",
            ),
            (
                "version = 1\n[components.api]\ninitial_version = \"1.0.0-rc.1\"\n",
                "initial_version",
            ),
            (
                "version = 1\n[components.api]\ninitial_version = \"\"\n",
                "initial_version",
            ),
            (
                "version = 1\n[components.api]\ninitial_version = 1\n",
                "initial_version",
            ),
        ] {
            let error = Config::parse(text).unwrap_err();
            assert!(error.0.contains(key), "{text:?}: {}", error.0);
        }
        let error = Config::parse("version = 1\n[components.api]\nversion_rule = \"contract\"\n")
            .unwrap_err();
        assert!(error.0.contains("version_rule"), "{}", error.0);
    }
}
