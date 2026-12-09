use std::{
    cell::RefCell,
    collections::HashMap,
    path::{Path, PathBuf},
};

use serde::Deserialize;

use crate::{utils::normalize_path, DarkluaError, Resources};

const LUAU_RC_FILE_NAME: &str = ".luaurc";

#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
pub(crate) struct LuauConfiguration {
    #[serde(default)]
    pub(crate) aliases: HashMap<String, PathBuf>,
}

fn find_luau_configuration_private(
    luau_file: &Path,
    resources: &Resources,
) -> Result<Option<LuauConfiguration>, DarkluaError> {
    log::debug!(
        "find {} files for '{}'",
        LUAU_RC_FILE_NAME,
        luau_file.display()
    );

    let mut configs = Vec::new();

    for ancestor in luau_file.ancestors() {
        let config_path = ancestor.join(LUAU_RC_FILE_NAME);

        if resources.exists(&config_path)? {
            let config = resources.get(&config_path)?;
            log::trace!(
                "attempt to parse luau configuration at '{}'",
                config_path.display()
            );

            let config: LuauConfiguration = serde_json::from_str(&config)?;
            log::debug!("found luau configuration at '{}'", config_path.display());

            configs.push((ancestor, config_path, config));
        }
    }

    if configs.is_empty() {
        return Ok(None);
    }

    let mut aliases = HashMap::new();

    for (directory, config_path, config) in configs.into_iter().rev() {
        let raw_aliases: HashMap<String, PathBuf> = config
            .aliases
            .into_iter()
            .map(|(mut key, value)| {
                key.insert(0, '@');
                (key, value)
            })
            .collect();

        let mut resolver = AliasResolver {
            directory,
            config_path: &config_path,
            raw_aliases: &raw_aliases,
            parent_aliases: &aliases,
            resolved: HashMap::new(),
            resolving: Vec::new(),
        };

        for name in raw_aliases.keys() {
            resolver.resolve(name)?;
        }

        let resolved = resolver.resolved;

        for (key, value) in resolved.iter() {
            log::trace!(" ⨽ parsed alias `{}` (`{}`)", key, value.display());
        }

        aliases.extend(resolved);
    }

    Ok(Some(LuauConfiguration { aliases }))
}

fn split_alias_path(path: &Path) -> Option<(String, PathBuf)> {
    let mut components = path.components();
    let first = components.next()?.as_os_str().to_str()?;

    if first.starts_with('@') {
        Some((first.to_owned(), components.as_path().to_path_buf()))
    } else {
        None
    }
}

struct AliasResolver<'a> {
    directory: &'a Path,
    config_path: &'a Path,
    raw_aliases: &'a HashMap<String, PathBuf>,
    parent_aliases: &'a HashMap<String, PathBuf>,
    resolved: HashMap<String, PathBuf>,
    resolving: Vec<String>,
}

impl AliasResolver<'_> {
    fn resolve(&mut self, name: &str) -> Result<Option<PathBuf>, DarkluaError> {
        if let Some(path) = self.resolved.get(name) {
            return Ok(Some(path.clone()));
        }

        let Some(raw_value) = self.raw_aliases.get(name) else {
            return Ok(self.parent_aliases.get(name).cloned());
        };

        if self.resolving.iter().any(|alias| alias == name) {
            let mut chain = self.resolving.clone();
            chain.push(name.to_owned());
            return Err(DarkluaError::custom(format!(
                "cyclic alias definition in `{}`: {}",
                self.config_path.display(),
                chain
                    .iter()
                    .map(|alias| format!("`{}`", alias))
                    .collect::<Vec<_>>()
                    .join(" -> ")
            )));
        }

        let path = if let Some((target, rest)) = split_alias_path(raw_value) {
            self.resolving.push(name.to_owned());
            let target_path = self.resolve(&target)?;
            self.resolving.pop();

            let target_path = target_path.ok_or_else(|| {
                DarkluaError::custom(format!(
                    "unknown alias `{}` used by alias `{}` in `{}`",
                    target,
                    name,
                    self.config_path.display()
                ))
            })?;

            normalize_path(target_path.join(rest))
        } else {
            normalize_path(self.directory.join(raw_value))
        };

        self.resolved.insert(name.to_owned(), path.clone());

        Ok(Some(path))
    }
}

thread_local! {
    static LUAU_RC_CACHE: RefCell<HashMap<Option<PathBuf>, Option<LuauConfiguration>>> =  RefCell::new(HashMap::new());
}

pub(crate) fn find_luau_configuration(
    luau_file: &Path,
    resources: &Resources,
) -> Result<Option<LuauConfiguration>, DarkluaError> {
    let key = luau_file.parent().map(Path::to_path_buf);

    LUAU_RC_CACHE.with(|luau_rc_cache| {
        {
            let cache = luau_rc_cache.borrow();

            let res = cache.get(&key);
            if let Some(res) = res {
                log::trace!(
                    "found luau configuration in cache for '{}'",
                    luau_file.display()
                );
                return Ok(res.clone());
            }
        }

        let mut cache = luau_rc_cache.borrow_mut();

        let value = find_luau_configuration_private(luau_file, resources)?;

        cache.insert(key, value.clone());

        Ok(value)
    })
}

pub fn clear_luau_configuration_cache() {
    LUAU_RC_CACHE.with(|luau_rc_cache| {
        let mut cache = luau_rc_cache.borrow_mut();
        cache.clear();
        log::debug!("luau configuration cache cleared");
    })
}
