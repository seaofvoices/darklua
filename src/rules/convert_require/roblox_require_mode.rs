use serde::{Deserialize, Serialize};

use crate::{
    frontend::DarkluaResult,
    nodes::{Arguments, Expression, FieldExpression, FunctionCall, IndexExpression, Prefix},
    rules::{
        convert_require::rojo_sourcemap::{InstanceStep, RojoSourcemap},
        require::path_utils::{get_relative_parent_path, get_relative_path},
        Context, RequireModeLike, SingularRequireMode,
    },
    utils, DarkluaError,
};

use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use super::{
    instance_path::{get_parent_instance, script_identifier},
    RobloxIndexStyle,
};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub struct RobloxRequireMode {
    rojo_sourcemap: Option<PathBuf>,
    #[serde(default, deserialize_with = "crate::utils::string_or_struct")]
    indexing_style: RobloxIndexStyle,
    #[serde(skip)]
    cached_sourcemap: Option<Arc<RojoSourcemap>>,
}

impl RequireModeLike for RobloxRequireMode {
    fn initialize(&mut self, context: &Context) -> DarkluaResult<()> {
        if let Some(ref rojo_sourcemap_path) = self
            .rojo_sourcemap
            .as_ref()
            .map(|rojo_sourcemap_path| context.project_location().join(rojo_sourcemap_path))
        {
            context.add_file_dependency(rojo_sourcemap_path.clone());

            let sourcemap_parent_location = get_relative_parent_path(rojo_sourcemap_path);
            let sourcemap = RojoSourcemap::parse(
                &context
                    .resources()
                    .get(rojo_sourcemap_path)
                    .map_err(|err| {
                        DarkluaError::from(err).context("while initializing Roblox require mode")
                    })?,
                sourcemap_parent_location,
            )
            .map_err(|err| {
                err.context(format!(
                    "unable to parse Rojo sourcemap at `{}`",
                    rojo_sourcemap_path.display()
                ))
            })?;
            self.cached_sourcemap = Some(Arc::new(sourcemap));
        }
        Ok(())
    }

    fn is_module_folder_name(&self, path: &Path) -> DarkluaResult<bool> {
        Ok(matches!(
            path.file_stem().and_then(std::ffi::OsStr::to_str),
            Some("init")
        ))
    }

    fn find_require(
        &self,
        call: &FunctionCall,
        context: &Context,
    ) -> DarkluaResult<Option<(PathBuf, SingularRequireMode)>> {
        self.resolve_require(call, context.current_path())
            .map(|x| x.map(|y| (y, SingularRequireMode::Roblox(self.clone()))))
    }

    fn generate_require<T: RequireModeLike>(
        &self,
        require_path: &Path,
        current: &T,
        context: &Context,
    ) -> DarkluaResult<Option<Arguments>> {
        let source_path = utils::normalize_path(context.current_path());
        log::trace!(
            "generate Roblox require for `{}` from `{}`",
            require_path.display(),
            source_path.display(),
        );

        if let Some((sourcemap, sourcemap_path)) = self
            .cached_sourcemap
            .as_ref()
            .zip(self.rojo_sourcemap.as_ref())
        {
            if let Some(require_relative_to_sourcemap) = get_relative_path(
                require_path,
                get_relative_parent_path(sourcemap_path),
                false,
            )? {
                log::trace!(
                    "  ⨽ use sourcemap at `{}` to find `{}`",
                    sourcemap_path.display(),
                    require_relative_to_sourcemap.display()
                );

                if let Some(instance_path) =
                    sourcemap.get_instance_path(&source_path, &require_relative_to_sourcemap)
                {
                    Ok(Some(Arguments::default().with_argument(
                        instance_path.convert(&self.indexing_style),
                    )))
                } else {
                    match (
                        sourcemap.exists(&source_path),
                        sourcemap.exists(&require_relative_to_sourcemap),
                    ) {
                        (true, true) => {
                            log::warn!(
                                "unable to get relative path to `{}` in sourcemap (from `{}`)",
                                require_relative_to_sourcemap.display(),
                                source_path.display()
                            );
                        }
                        (false, _) => {
                            log::warn!(
                                "unable to find source path `{}` in sourcemap",
                                source_path.display()
                            );
                        }
                        (true, false) => {
                            log::warn!(
                                "unable to find path `{}` in sourcemap (from `{}`)",
                                require_relative_to_sourcemap.display(),
                                source_path.display()
                            );
                        }
                    }
                    Ok(None)
                }
            } else {
                log::debug!(
                    "unable to get relative path from sourcemap for `{}`",
                    require_path.display()
                );
                Ok(None)
            }
        } else if let Some(relative_require_path) =
            get_relative_path(require_path, &source_path, true)?
        {
            log::trace!(
                "make require path relative to source: `{}`",
                relative_require_path.display()
            );

            let require_is_module_folder_name =
                current.is_module_folder_name(&relative_require_path)?;
            // if we are about to make a require to a path like `./x/y/z/init.lua`
            // we can pop the last component from the path
            let take_components = relative_require_path
                .components()
                .count()
                .saturating_sub(if require_is_module_folder_name { 1 } else { 0 });
            let mut path_components = relative_require_path.components().take(take_components);

            if let Some(first_component) = path_components.next() {
                let source_is_module_folder_name = current.is_module_folder_name(&source_path)?;

                let instance_path = path_components.try_fold(
                    match first_component {
                        Component::CurDir => {
                            if source_is_module_folder_name {
                                script_identifier().into()
                            } else {
                                get_parent_instance(script_identifier())
                            }
                        }
                        Component::ParentDir => {
                            if source_is_module_folder_name {
                                get_parent_instance(script_identifier())
                            } else {
                                get_parent_instance(get_parent_instance(script_identifier()))
                            }
                        }
                        Component::Normal(_) => {
                            return Err(DarkluaError::custom(format!(
                                concat!(
                                    "unable to convert path `{}`: the require path should be ",
                                    "relative and start with `.` or `..` (got `{}`)"
                                ),
                                require_path.display(),
                                relative_require_path.display(),
                            )))
                        }
                        Component::Prefix(_) | Component::RootDir => {
                            return Err(DarkluaError::custom(format!(
                                concat!(
                                    "unable to convert absolute path `{}`: ",
                                    "without a provided Rojo sourcemap, ",
                                    "darklua can only convert relative paths ",
                                    "(starting with `.` or `..`)"
                                ),
                                require_path.display(),
                            )))
                        }
                    },
                    |instance: Prefix, component| match component {
                        Component::CurDir => Ok(instance),
                        Component::ParentDir => Ok(get_parent_instance(instance)),
                        Component::Normal(name) => utils::convert_os_string(name)
                            .map(|child_name| self.indexing_style.index(instance, child_name)),
                        Component::Prefix(_) | Component::RootDir => {
                            Err(DarkluaError::custom(format!(
                                "unable to convert path `{}`: unexpected component in relative path `{}`",
                                require_path.display(),
                                relative_require_path.display(),
                            )))
                        },
                    },
                )?;

                Ok(Some(Arguments::default().with_argument(instance_path)))
            } else {
                Err(DarkluaError::custom(format!(
                    "unable to convert path `{}` from `{}` without a sourcemap: the relative path is empty `{}`",
                    require_path.display(),
                    source_path.display(),
                    relative_require_path.display(),
                )))
            }
        } else {
            Err(DarkluaError::custom(format!(
                concat!(
                    "unable to convert path `{}` from `{}` without a sourcemap: unable to ",
                    "make the require path relative to the source file"
                ),
                require_path.display(),
                source_path.display(),
            )))
        }
    }
}

#[derive(Deserialize)]
struct RojoTree {
    #[serde(rename = "$path")]
    path: PathBuf,
}

#[derive(Deserialize)]
struct RojoProject {
    tree: RojoTree,
}

impl RobloxRequireMode {
    #[cfg(test)]
    pub(crate) fn with_parsed_sourcemap(content: &str, relative_to: impl AsRef<Path>) -> Self {
        Self {
            cached_sourcemap: Some(Arc::new(
                RojoSourcemap::parse(content, relative_to).expect("unable to parse sourcemap"),
            )),
            ..Default::default()
        }
    }

    pub(crate) fn resolve_require(
        &self,
        call: &FunctionCall,
        source: &Path,
    ) -> DarkluaResult<Option<PathBuf>> {
        let steps = parse_roblox_segments(call)?;
        if let Some(sourcemap) = self.cached_sourcemap.as_ref() {
            if let Some(resolved) = sourcemap.resolve_instance_path(source, &steps) {
                log::trace!(
                    "resolved roblox require in sourcemap from `{}` -> `{}`",
                    source.display(),
                    resolved.display()
                );
                return Ok(Some(resolved));
            }
        }
        apply_steps_to_path(&steps, source)
    }
}

fn parse_roblox_segments(call: &FunctionCall) -> DarkluaResult<Vec<InstanceStep>> {
    let Arguments::Tuple(args) = call.get_arguments() else {
        Err(
            DarkluaError::custom("unexpected require call, only accepts tuples")
                .context("while finding roblox requires"),
        )?
    };

    let mut steps = Vec::<InstanceStep>::new();
    let is_script = match args.iter_values().next() {
        Some(Expression::Field(field)) => parse_roblox_field(field, &mut steps)?,
        Some(Expression::Index(index)) => parse_roblox_index(index, &mut steps)?,
        Some(Expression::Call(call)) => parse_ffc_wfc(call, &mut steps)?,
        _ => Err(DarkluaError::custom(
            "unexpected require argument, only accepts fields or indexes",
        )
        .context("while getting roblox path"))?,
    };

    if !is_script {
        Err(
            DarkluaError::custom("roblox requires must start with `script.`")
                .context("while getting roblox require path"),
        )?
    }

    steps.reverse();
    Ok(steps)
}

pub fn parse_roblox(call: &FunctionCall, starting_path: &Path) -> DarkluaResult<Option<PathBuf>> {
    let steps = parse_roblox_segments(call)?;
    apply_steps_to_path(&steps, starting_path)
}

fn apply_steps_to_path(
    steps: &[InstanceStep],
    starting_path: &Path,
) -> DarkluaResult<Option<PathBuf>> {
    let mut parents = 0usize;
    let mut remaining_children = Vec::<&str>::new();
    for step in steps {
        match step {
            InstanceStep::Parent => {
                if remaining_children.is_empty() {
                    parents += 1;
                } else {
                    remaining_children.pop();
                }
            }
            InstanceStep::Child(name) => {
                remaining_children.push(name);
            }
        }
    }

    let is_init = matches!(
        starting_path.file_stem().and_then(std::ffi::OsStr::to_str),
        Some("init")
    );
    let pops = if is_init {
        1 + parents
    } else if parents > 0 || !remaining_children.is_empty() {
        parents.max(1)
    } else {
        0
    };

    let mut current_path = starting_path.to_path_buf();
    for _ in 0..pops {
        current_path.pop();
    }

    for child in remaining_children {
        current_path.push(child);
    }

    let mut project_json = current_path.clone();
    project_json.push("default.project.json");
    if let Ok(project_json) = std::fs::File::open(project_json) {
        let project_data: RojoProject = serde_json::from_reader(project_json)?;
        current_path.push(project_data.tree.path)
    }

    Ok(Some(current_path))
}

fn parse_ffc_wfc(call: &FunctionCall, steps: &mut Vec<InstanceStep>) -> DarkluaResult<bool> {
    if let Some(x) = call.get_method() {
        if !matches!(x.get_name().as_str(), "FindFirstChild" | "WaitForChild") {
            Err(DarkluaError::custom("invalid method call found")
                .context("while parsing FFC/WFC in require"))?
        }
    } else {
        Err(DarkluaError::custom("only method calls are accepted")
            .context("while parsing FFC/WFC in require"))?
    }

    let child_name = match call.get_arguments() {
        Arguments::String(x) => x.clone().into_string().unwrap_or_default(),
        Arguments::Tuple(x) => x
            .iter_values()
            .next()
            .and_then(|x| match x {
                Expression::String(x) => x.clone().into_string(),
                _ => None,
            })
            .ok_or(
                DarkluaError::custom("no arguments found for method call")
                    .context("while parsing FFC/WFC in require"),
            )?,
        _ => Err(DarkluaError::custom(
            "only string and tuple arguments are accepted for method calls",
        )
        .context("while parsing FFC/WFC in require"))?,
    };
    steps.push(InstanceStep::Child(child_name));

    parse_roblox_prefix(call.get_prefix(), steps)
}

fn parse_roblox_prefix(prefix: &Prefix, steps: &mut Vec<InstanceStep>) -> DarkluaResult<bool> {
    match prefix {
        Prefix::Field(x) => parse_roblox_field(x, steps),
        Prefix::Index(x) => parse_roblox_index(x, steps),
        Prefix::Identifier(x) => Ok(x.get_name() == "script"),
        Prefix::Call(x) => parse_ffc_wfc(x, steps),
        _ => Err(
            DarkluaError::custom("unexpected prefix, only constants accepted")
                .context("while parsing roblox require"),
        )?,
    }
}

fn parse_roblox_field(
    field: &FieldExpression,
    steps: &mut Vec<InstanceStep>,
) -> DarkluaResult<bool> {
    push_named_step(field.get_field().get_name(), steps);
    parse_roblox_prefix(field.get_prefix(), steps)
}

fn parse_roblox_index(
    index: &IndexExpression,
    steps: &mut Vec<InstanceStep>,
) -> DarkluaResult<bool> {
    match index.get_index() {
        Expression::String(x) => {
            push_named_step(x.get_string_value().unwrap_or_default(), steps);
        }
        // `script[name]` indexes with the value of a variable, which cannot be resolved statically
        _ => Err(
            DarkluaError::custom("unexpected expression, only constants accepted")
                .context("while parsing roblox require"),
        )?,
    }
    parse_roblox_prefix(index.get_prefix(), steps)
}

fn push_named_step(name: &str, steps: &mut Vec<InstanceStep>) {
    if name == "Parent" {
        steps.push(InstanceStep::Parent);
    } else {
        steps.push(InstanceStep::Child(name.to_string()));
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::nodes::LastStatement;

    fn parent() -> InstanceStep {
        InstanceStep::Parent
    }

    fn child(name: &str) -> InstanceStep {
        InstanceStep::Child(name.to_owned())
    }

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

    mod parse_segments {
        use super::*;

        fn segments(code: &str) -> Vec<InstanceStep> {
            parse_roblox_segments(&parse_call(code)).expect("unable to parse roblox require")
        }

        fn segments_error(code: &str) {
            assert!(
                parse_roblox_segments(&parse_call(code)).is_err(),
                "expected `{}` to fail parsing",
                code
            );
        }

        #[test]
        fn field_child() {
            assert_eq!(segments("require(script.value)"), vec![child("value")]);
        }

        #[test]
        fn parent_then_child() {
            assert_eq!(
                segments("require(script.Parent.value)"),
                vec![parent(), child("value")]
            );
        }

        #[test]
        fn multiple_parents() {
            assert_eq!(
                segments("require(script.Parent.Parent.Lib.format)"),
                vec![parent(), parent(), child("Lib"), child("format")]
            );
        }

        #[test]
        fn string_index() {
            assert_eq!(
                segments("require(script.Parent['my module'])"),
                vec![parent(), child("my module")]
            );
        }

        #[test]
        fn string_index_parent() {
            assert_eq!(
                segments("require(script['Parent'].value)"),
                vec![parent(), child("value")]
            );
        }

        #[test]
        fn find_first_child() {
            assert_eq!(
                segments("require(script.Parent:FindFirstChild('value'))"),
                vec![parent(), child("value")]
            );
        }

        #[test]
        fn wait_for_child_with_string_call() {
            assert_eq!(
                segments("require(script.Parent:WaitForChild 'value')"),
                vec![parent(), child("value")]
            );
        }

        #[test]
        fn chained_method_calls() {
            assert_eq!(
                segments("require(script:FindFirstChild('Lib'):WaitForChild('format'))"),
                vec![child("Lib"), child("format")]
            );
        }

        #[test]
        fn field_after_method_call() {
            assert_eq!(
                segments("require(script.Parent:FindFirstChild('Lib').format)"),
                vec![parent(), child("Lib"), child("format")]
            );
        }

        #[test]
        fn error_when_not_starting_with_script() {
            segments_error("require(game.ReplicatedStorage.value)");
        }

        #[test]
        fn error_with_variable_index() {
            segments_error("require(script.Parent[name])");
        }

        #[test]
        fn error_with_unsupported_method() {
            segments_error("require(script.Parent:FindFirstAncestor('value'))");
        }

        #[test]
        fn error_with_function_call() {
            segments_error("require(script.Parent.FindFirstChild('value'))");
        }

        #[test]
        fn error_with_string_argument() {
            segments_error("require('./value')");
        }

        #[test]
        fn error_with_non_string_method_argument() {
            segments_error("require(script:FindFirstChild(name))");
        }
    }

    mod apply_steps {
        use super::*;

        fn resolve(steps: &[InstanceStep], source: &str) -> PathBuf {
            apply_steps_to_path(steps, Path::new(source))
                .expect("unable to apply steps")
                .expect("expected a path")
        }

        #[test]
        fn sibling_from_module() {
            assert_eq!(
                resolve(&[parent(), child("value")], "src/main.lua"),
                PathBuf::from("src/value")
            );
        }

        #[test]
        fn grand_parent_from_module() {
            assert_eq!(
                resolve(&[parent(), parent(), child("value")], "src/lib/main.lua"),
                PathBuf::from("src/value")
            );
        }

        #[test]
        fn child_from_init_module() {
            assert_eq!(
                resolve(&[child("value")], "src/lib/init.lua"),
                PathBuf::from("src/lib/value")
            );
        }

        #[test]
        fn child_from_init_luau_module() {
            assert_eq!(
                resolve(&[child("value")], "src/lib/init.luau"),
                PathBuf::from("src/lib/value")
            );
        }

        #[test]
        fn sibling_from_init_module() {
            assert_eq!(
                resolve(&[parent(), child("value")], "src/lib/init.lua"),
                PathBuf::from("src/value")
            );
        }

        #[test]
        fn parent_module_from_init_module() {
            assert_eq!(
                resolve(&[parent()], "src/lib/init.lua"),
                PathBuf::from("src")
            );
        }

        #[test]
        fn child_from_regular_module_resolves_as_sibling() {
            assert_eq!(
                resolve(&[child("value")], "src/main.lua"),
                PathBuf::from("src/value")
            );
        }

        #[test]
        fn child_then_parent_cancels_out() {
            assert_eq!(
                resolve(
                    &[parent(), child("a"), parent(), child("b")],
                    "src/main.lua"
                ),
                PathBuf::from("src/b")
            );
        }
    }

    mod resolve_require {
        use super::*;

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
                }
            ]
        }"#;

        fn with_sourcemap() -> RobloxRequireMode {
            RobloxRequireMode::with_parsed_sourcemap(SOURCEMAP, "")
        }

        fn resolve(mode: &RobloxRequireMode, code: &str, source: &str) -> Option<PathBuf> {
            mode.resolve_require(&parse_call(code), Path::new(source))
                .expect("unable to resolve require")
        }

        #[test]
        fn uses_sourcemap_instance_names() {
            assert_eq!(
                resolve(
                    &with_sourcemap(),
                    "require(script.Parent.Renamed)",
                    "src/main.lua"
                ),
                Some(PathBuf::from("src/lib/init.luau"))
            );
        }

        #[test]
        fn uses_sourcemap_for_nested_child_from_init() {
            assert_eq!(
                resolve(
                    &with_sourcemap(),
                    "require(script.Renamed.format)",
                    "src/init.lua"
                ),
                Some(PathBuf::from("src/lib/format.lua"))
            );
        }

        #[test]
        fn uses_sourcemap_with_unnormalized_source() {
            assert_eq!(
                resolve(
                    &with_sourcemap(),
                    "require(script.Parent)",
                    "src/./lib/format.lua"
                ),
                Some(PathBuf::from("src/lib/init.luau"))
            );
        }

        #[test]
        fn falls_back_to_file_system_when_instance_is_missing() {
            assert_eq!(
                resolve(
                    &with_sourcemap(),
                    "require(script.Parent.missing)",
                    "src/main.lua"
                ),
                Some(PathBuf::from("src/missing"))
            );
        }

        #[test]
        fn falls_back_to_file_system_when_source_is_not_in_sourcemap() {
            assert_eq!(
                resolve(
                    &with_sourcemap(),
                    "require(script.Parent.Renamed)",
                    "other/main.lua"
                ),
                Some(PathBuf::from("other/Renamed"))
            );
        }

        #[test]
        fn without_sourcemap_uses_file_system() {
            assert_eq!(
                resolve(
                    &RobloxRequireMode::default(),
                    "require(script.Parent.Renamed)",
                    "src/main.lua"
                ),
                Some(PathBuf::from("src/Renamed"))
            );
        }

        #[test]
        fn invalid_require_is_an_error() {
            assert!(with_sourcemap()
                .resolve_require(&parse_call("require(game.Foo)"), Path::new("src/main.lua"))
                .is_err());
        }
    }
}
