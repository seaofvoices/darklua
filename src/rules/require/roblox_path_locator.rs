use std::path::{Path, PathBuf};

use crate::{
    nodes::FunctionCall,
    rules::{
        require::{
            hybrid_path_locator::SingularPathLocator, path_iterator,
            path_utils::is_require_relative, PathLocator,
        },
        RobloxRequireMode,
    },
    utils, DarkluaError, Resources,
};

#[derive(Clone, Debug)]
pub(crate) struct RobloxPathLocator<'b, 'resources> {
    roblox_require_mode: RobloxRequireMode,
    _extra_module_relative_location: &'b Path,
    resources: &'resources Resources,
}

impl<'b, 'resources> RobloxPathLocator<'b, 'resources> {
    pub(crate) fn new(
        roblox_require_mode: RobloxRequireMode,
        extra_module_relative_location: &'b Path,
        resources: &'resources Resources,
    ) -> Self {
        Self {
            roblox_require_mode,
            _extra_module_relative_location: extra_module_relative_location,
            resources,
        }
    }
}

impl PathLocator for RobloxPathLocator<'_, '_> {
    fn match_path_require_call(
        &self,
        call: &FunctionCall,
        source: &Path,
    ) -> Option<(PathBuf, SingularPathLocator<'_, '_>)> {
        self.roblox_require_mode
            .resolve_require(call, source)
            .ok()
            .flatten()
            .and_then(|x| {
                let mut source_parent = utils::normalize_path(source);
                source_parent.pop();
                pathdiff::diff_paths(utils::normalize_path(x), source_parent).map(|rel| {
                    if is_require_relative(&rel) {
                        rel
                    } else {
                        PathBuf::from("./").join(rel)
                    }
                })
            })
            .map(|x| (x, SingularPathLocator::Roblox(self.clone())))
    }

    fn find_require_path(
        &self,
        path: impl Into<PathBuf>,
        source: &Path,
    ) -> Result<PathBuf, crate::DarkluaError> {
        let mut path: PathBuf = path.into();
        log::trace!(
            "find require path for `{}` from `{}`",
            path.display(),
            source.display()
        );

        if is_require_relative(&path) {
            let mut new_path = source.to_path_buf();
            new_path.pop();
            new_path.push(path);
            path = new_path;
        }

        let normalized_path = utils::normalize_path_with_current_dir(&path);
        for potential_path in path_iterator::find_require_paths(&normalized_path, "init") {
            if self.resources.is_file(&potential_path)? {
                return Ok(utils::normalize_path_with_current_dir(potential_path));
            }
        }

        Err(
            DarkluaError::resource_not_found(&normalized_path).context(format!(
                "tried `{}`",
                path_iterator::find_require_paths(&normalized_path, "init")
                    .map(|potential_path| potential_path.display().to_string())
                    .collect::<Vec<_>>()
                    .join("`, `")
            )),
        )
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::nodes::{Expression, LastStatement};

    const SOURCEMAP: &str = r#"{
        "name": "Project",
        "className": "ModuleScript",
        "filePaths": ["src/init.lua", "default.project.json"],
        "children": [
            { "name": "main", "className": "ModuleScript", "filePaths": ["src/main.lua"] },
            {
                "name": "Renamed",
                "className": "ModuleScript",
                "filePaths": ["src/lib/init.luau"],
                "children": [
                    { "name": "format", "className": "ModuleScript", "filePaths": ["src/lib/format.lua"] }
                ]
            },
            {
                "name": "Packages",
                "className": "Folder",
                "children": [
                    { "name": "Pkg", "className": "ModuleScript", "filePaths": ["Packages/Pkg/init.lua"] }
                ]
            }
        ]
    }"#;

    fn parse_call(code: &str) -> FunctionCall {
        let block = crate::Parser::default()
            .parse(&format!("return {}", code))
            .expect("unable to parse code");
        match block.get_last_statement() {
            Some(LastStatement::Return(statement)) => match statement.iter_expressions().next() {
                Some(Expression::Call(call)) => call.as_ref().clone(),
                _ => panic!("expected a function call in `{}`", code),
            },
            _ => panic!("expected a return statement"),
        }
    }

    fn match_path(mode: RobloxRequireMode, code: &str, source: &str) -> Option<PathBuf> {
        let resources = Resources::from_memory();
        let locator = RobloxPathLocator::new(mode, Path::new(""), &resources);
        locator
            .match_path_require_call(&parse_call(code), Path::new(source))
            .map(|(path, _)| path)
    }

    fn with_sourcemap() -> RobloxRequireMode {
        RobloxRequireMode::with_parsed_sourcemap(SOURCEMAP, "")
    }

    #[test]
    fn sibling_from_sourcemap_is_relative_to_current_dir() {
        assert_eq!(
            match_path(
                with_sourcemap(),
                "require(script.Parent.Renamed)",
                "src/main.lua"
            ),
            Some(PathBuf::from("./lib/init.luau"))
        );
    }

    #[test]
    fn child_from_sourcemap_in_init_module() {
        assert_eq!(
            match_path(
                with_sourcemap(),
                "require(script.Renamed.format)",
                "src/init.lua"
            ),
            Some(PathBuf::from("./lib/format.lua"))
        );
    }

    #[test]
    fn parent_directory_from_sourcemap_has_no_current_dir_prefix() {
        assert_eq!(
            match_path(
                with_sourcemap(),
                "require(script.Parent.Parent.Packages.Pkg)",
                "src/lib/format.lua"
            ),
            Some(PathBuf::from("../../Packages/Pkg/init.lua"))
        );
    }

    #[test]
    fn unnormalized_source_path() {
        assert_eq!(
            match_path(
                with_sourcemap(),
                "require(script.Parent.Renamed)",
                "./src/main.lua"
            ),
            Some(PathBuf::from("./lib/init.luau"))
        );
    }

    #[test]
    fn without_sourcemap_sibling() {
        assert_eq!(
            match_path(
                RobloxRequireMode::default(),
                "require(script.Parent.value)",
                "src/main.lua"
            ),
            Some(PathBuf::from("./value"))
        );
    }

    #[test]
    fn without_sourcemap_parent_sibling() {
        assert_eq!(
            match_path(
                RobloxRequireMode::default(),
                "require(script.Parent.Parent.value)",
                "src/lib/main.lua"
            ),
            Some(PathBuf::from("../value"))
        );
    }

    #[test]
    fn invalid_require_does_not_match() {
        assert_eq!(
            match_path(
                with_sourcemap(),
                "require(game.ReplicatedStorage.value)",
                "src/main.lua"
            ),
            None
        );
    }
}
