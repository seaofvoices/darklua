use darklua_core::{rules::Rule, Options, Resources};

use crate::utils;

use super::memory_resources;

test_rule!(
    convert_path_require_to_roblox,
    json5::from_str::<Box<dyn Rule>>(
        r#"{
            rule: 'convert_require',
            current: 'path',
            target: { name: 'roblox', indexing_style: 'find_first_child' },
        }"#
    ).unwrap(),
    resources = memory_resources!(
        "src/test/init.lua" => "return nil",
        "src/test/init.luau" => "return nil",
        "src/test/module.lua" => "return nil",
        "src/test/module.luau" => "return nil",
        "src/test/folder/lib.lua" => "return nil",
        "src/sub/lib.lua" => "return nil",
        "src/format.lua" => "return nil",
        // data files
        "src/data-json.json" => "[1, 2, 3]",
        "src/data-json5.json5" => "{ hello: 1 }",
        "src/data-yml.yml" => "value: 1",
        "src/data-toml.toml" => "value = 1",
        "src/data-text.txt" => "some text",

        "project.lua" => "return nil",
    ),
    test_file_name = "src/test/runner.lua",
    sibling_module("local module = require('./module.lua')")
        => "local module = require(script.Parent:FindFirstChild('module'))",
    sibling_luau_module("local module = require('./module.luau')")
        => "local module = require(script.Parent:FindFirstChild('module'))",
    sibling_folder_module("local module = require('./module')")
        => "local module = require(script.Parent:FindFirstChild('module'))",
    sibling_module_is_init_file_with_extension("local module = require('./init.lua')")
        => "local module = require(script.Parent)",
    sibling_module_is_init_file_with_luau_extension("local module = require('./init.luau')")
        => "local module = require(script.Parent)",
    module_nested_in_sibling_folder("local module = require('./folder/lib.lua')")
        => "local module = require(script.Parent:FindFirstChild('folder'):FindFirstChild('lib'))",
    module_in_parent("local module = require('../format.lua')")
        => "local module = require(script.Parent.Parent:FindFirstChild('format'))",
    module_nested_in_folder_from_parent("local module = require('../sub/lib.lua')")
        => "local module = require(script.Parent.Parent:FindFirstChild('sub'):FindFirstChild('lib'))",
    module_in_double_parent("local module = require('../../project.lua')")
        => "local module = require(script.Parent.Parent.Parent:FindFirstChild('project'))",
    module_in_parent_with_current_dir("local module = require('.././format.lua')")
        => "local module = require(script.Parent.Parent:FindFirstChild('format'))",
    // data file requires
    json_data_module_in_parent("local module = require('../data-json.json')")
        => "local module = require(script.Parent.Parent:FindFirstChild('data-json'))",
    json5_data_module_in_parent("local module = require('../data-json5.json5')")
        => "local module = require(script.Parent.Parent:FindFirstChild('data-json5'))",
    yml_data_module_in_parent("local module = require('../data-yml.yml')")
        => "local module = require(script.Parent.Parent:FindFirstChild('data-yml'))",
    toml_data_module_in_parent("local module = require('../data-toml.toml')")
        => "local module = require(script.Parent.Parent:FindFirstChild('data-toml'))",
    text_data_module_in_parent("local module = require('../data-text.txt')")
        => "local module = require(script.Parent.Parent:FindFirstChild('data-text'))",
);

test_rule!(
    convert_path_require_to_roblox_with_wait_for_child,
    json5::from_str::<Box<dyn Rule>>(
        r#"{
            rule: 'convert_require',
            current: 'path',
            target: { name: 'roblox', indexing_style: 'wait_for_child' },
        }"#
    ).unwrap(),
    resources = memory_resources!(
        "src/test/init.lua" => "return nil",
        "src/test/init.luau" => "return nil",
        "src/test/module.lua" => "return nil",
        "src/test/module.luau" => "return nil",
        "src/test/folder/lib.lua" => "return nil",
        "src/sub/lib.lua" => "return nil",
        "src/format.lua" => "return nil",
        // data files
        "src/data-json.json" => "[1, 2, 3]",
        "src/data-json5.json5" => "{ hello: 1 }",
        "src/data-yml.yml" => "value: 1",
        "src/data-toml.toml" => "value = 1",
        "src/data-text.txt" => "some text",

        "project.lua" => "return nil",
    ),
    test_file_name = "src/test/runner.lua",
    sibling_module("local module = require('./module.lua')")
        => "local module = require(script.Parent:WaitForChild('module'))",
    sibling_luau_module("local module = require('./module.luau')")
        => "local module = require(script.Parent:WaitForChild('module'))",
    sibling_folder_module("local module = require('./module')")
        => "local module = require(script.Parent:WaitForChild('module'))",
    sibling_module_is_init_file_with_extension("local module = require('./init.lua')")
        => "local module = require(script.Parent)",
    sibling_module_is_init_file_with_luau_extension("local module = require('./init.luau')")
        => "local module = require(script.Parent)",
    module_nested_in_sibling_folder("local module = require('./folder/lib.lua')")
        => "local module = require(script.Parent:WaitForChild('folder'):WaitForChild('lib'))",
    module_in_parent("local module = require('../format.lua')")
        => "local module = require(script.Parent.Parent:WaitForChild('format'))",
    module_nested_in_folder_from_parent("local module = require('../sub/lib.lua')")
        => "local module = require(script.Parent.Parent:WaitForChild('sub'):WaitForChild('lib'))",
    module_in_double_parent("local module = require('../../project.lua')")
        => "local module = require(script.Parent.Parent.Parent:WaitForChild('project'))",
    module_in_parent_with_current_dir("local module = require('.././format.lua')")
        => "local module = require(script.Parent.Parent:WaitForChild('format'))",
    // data file requires
    json_data_module_in_parent("local module = require('../data-json.json')")
        => "local module = require(script.Parent.Parent:WaitForChild('data-json'))",
    json5_data_module_in_parent("local module = require('../data-json5.json5')")
        => "local module = require(script.Parent.Parent:WaitForChild('data-json5'))",
    yml_data_module_in_parent("local module = require('../data-yml.yml')")
        => "local module = require(script.Parent.Parent:WaitForChild('data-yml'))",
    toml_data_module_in_parent("local module = require('../data-toml.toml')")
        => "local module = require(script.Parent.Parent:WaitForChild('data-toml'))",
    text_data_module_in_parent("local module = require('../data-text.txt')")
        => "local module = require(script.Parent.Parent:WaitForChild('data-text'))",
);

test_rule!(
    convert_path_require_to_roblox_with_property_index,
    json5::from_str::<Box<dyn Rule>>(
        r#"{
            rule: 'convert_require',
            current: 'path',
            target: { name: 'roblox', indexing_style: 'property' },
        }"#
    ).unwrap(),
    resources = memory_resources!(
        "src/test/init.lua" => "return nil",
        "src/test/init.luau" => "return nil",
        "src/test/module.lua" => "return nil",
        "src/test/module.luau" => "return nil",
        "src/test/folder/lib.lua" => "return nil",
        "src/sub/lib.lua" => "return nil",
        "src/format.lua" => "return nil",
        "project.lua" => "return nil",
        // data files
        "src/data-json.json" => "[1, 2, 3]",
        "src/data-json5.json5" => "{ hello: 1 }",
        "src/data-yml.yml" => "value: 1",
        "src/data-toml.toml" => "value = 1",
        "src/data-text.txt" => "some text",
        // specific to property index style tests
        "src/test/while.lua" => "return nil",
        "src/test/a module.lua" => "return nil",
    ),
    test_file_name = "src/test/runner.lua",
    sibling_module("local module = require('./module.lua')")
        => "local module = require(script.Parent.module)",
    sibling_luau_module("local module = require('./module.luau')")
        => "local module = require(script.Parent.module)",
    sibling_folder_module("local module = require('./module')")
        => "local module = require(script.Parent.module)",
    sibling_module_is_init_file_with_extension("local module = require('./init.lua')")
        => "local module = require(script.Parent)",
    sibling_module_is_init_file_with_luau_extension("local module = require('./init.luau')")
        => "local module = require(script.Parent)",
    module_nested_in_sibling_folder("local module = require('./folder/lib.lua')")
        => "local module = require(script.Parent.folder.lib)",
    module_in_parent("local module = require('../format.lua')")
        => "local module = require(script.Parent.Parent.format)",
    module_nested_in_folder_from_parent("local module = require('../sub/lib.lua')")
        => "local module = require(script.Parent.Parent.sub.lib)",
    module_in_double_parent("local module = require('../../project.lua')")
        => "local module = require(script.Parent.Parent.Parent.project)",
    module_in_parent_with_current_dir("local module = require('.././format.lua')")
        => "local module = require(script.Parent.Parent.format)",
    // data file requires
    json_data_module_in_parent("local module = require('../data-json.json')")
        => "local module = require(script.Parent.Parent['data-json'])",
    json5_data_module_in_parent("local module = require('../data-json5.json5')")
        => "local module = require(script.Parent.Parent['data-json5'])",
    yml_data_module_in_parent("local module = require('../data-yml.yml')")
        => "local module = require(script.Parent.Parent['data-yml'])",
    toml_data_module_in_parent("local module = require('../data-toml.toml')")
        => "local module = require(script.Parent.Parent['data-toml'])",
    text_data_module_in_parent("local module = require('../data-text.txt')")
        => "local module = require(script.Parent.Parent['data-text'])",
    // specific to property index style
    sibling_module_with_keyword_name("local module = require('./while.lua')")
        => "local module = require(script.Parent['while'])",
    sibling_module_with_name_with_space("local module = require('./a module.lua')")
        => "local module = require(script.Parent['a module'])",
);

test_rule!(
    convert_path_require_to_path,
    json5::from_str::<Box<dyn Rule>>(
        r#"{
            rule: 'convert_require',
            current: {
                name: 'path',
                sources: { '@value': './value', '@format': '../format' }
            },
            target: {
                name: 'path',
                sources: { '@value': './value' },
            },
        }"#
    ).unwrap(),
    resources = memory_resources!(
        "src/test/module.luau" => "return nil",
        "src/test/value/default.luau" => "return nil",
        "src/test/value/init.luau" => "return nil",
        "src/test/init.luau" => "return nil",
        "src/test/folder/lib.luau" => "return nil",
        "src/sub/lib.luau" => "return nil",
        "src/format.luau" => "return nil",
        "project.luau" => "return nil",
        // data files
        "src/data-json.json" => "[1, 2, 3]",
        "src/data-json5.json5" => "{ hello: 1 }",
        "src/data-yml.yml" => "value: 1",
        "src/data-toml.toml" => "value = 1",
        "src/data-text.txt" => "some text",
        // specific to alias tests
        "src/test/while.luau" => "return nil",
        "src/test/a module.luau" => "return nil",
    ),
    test_file_name = "src/test/runner.luau",
    // alias conversions
    alias_conversion("local module = require('@value')")
        => "local module = require('@value')",
    removed_alias("local module = require('@format')")
        => "local module = require('../format')",
    nested_alias_conversion("local module = require('@value/default')")
        => "local module = require('@value/default')",
    // Relative path conversions
    relative_path_conversion("local module = require('./module')")
        => "local module = require('./module')",
    relative_path_conversion_with_extension("local module = require('./module.luau')")
        => "local module = require('./module')",
    parent_path_conversion("local module = require('../format')")
        => "local module = require('../format')",
    nested_parent_path_conversion("local module = require('../sub/lib')")
        => "local module = require('../sub/lib')",
    double_parent_path_conversion("local module = require('../../project')")
        => "local module = require('../../project')",
    // Init file conversions
    init_file_conversion("local module = require('./init')")
        => "local module = require('.')",
    // data file requires
    json_data_module_in_parent("local module = require('../data-json.json')")
        => "local module = require('../data-json')",
    json5_data_module_in_parent("local module = require('../data-json5.json5')")
        => "local module = require('../data-json5')",
    yml_data_module_in_parent("local module = require('../data-yml.yml')")
        => "local module = require('../data-yml')",
    toml_data_module_in_parent("local module = require('../data-toml.toml')")
        => "local module = require('../data-toml')",
    text_data_module_in_parent("local module = require('../data-text.txt')")
        => "local module = require('../data-text')",
);

test_rule!(
    convert_path_require_to_path_from_init_module,
    json5::from_str::<Box<dyn Rule>>(
        r#"{
            rule: 'convert_require',
            current: {
                name: 'path',
                sources: { '@value': './value', '@format': '../format' }
            },
            target: {
                name: 'path',
                sources: { '@value': './value' },
            },
        }"#
    ).unwrap(),
    resources = memory_resources!(
        "src/test/module.luau" => "return nil",
        "src/test/value/default.luau" => "return nil",
        "src/test/value/init.luau" => "return nil",
        "src/test/folder/lib.luau" => "return nil",
        "src/sub/lib.luau" => "return nil",
        "src/format.luau" => "return nil",
        "project.luau" => "return nil",
    ),
    test_file_name = "src/test/init.luau",
    // alias conversions
    alias_conversion("local module = require('@value')")
        => "local module = require('@value')",
    removed_alias("local module = require('@format')")
        => "local module = require('../format')",
    nested_alias_conversion("local module = require('@value/default')")
        => "local module = require('@value/default')",
    // Relative path conversions
    relative_path_conversion("local module = require('./module')")
        => "local module = require('./module')",
    relative_path_conversion_with_extension("local module = require('./module.luau')")
        => "local module = require('./module')",
    parent_path_conversion("local module = require('../format')")
        => "local module = require('../format')",
    nested_parent_path_conversion("local module = require('../sub/lib')")
        => "local module = require('../sub/lib')",
    double_parent_path_conversion("local module = require('../../project')")
        => "local module = require('../../project')",
);

test_rule!(
    convert_path_require_to_luau,
    json5::from_str::<Box<dyn Rule>>(
        r#"{
            rule: 'convert_require',
            current: {
                name: 'path',
                sources: { '@value': './value', '@format': '../format' }
            },
            target: {
                name: 'luau',
                aliases: { '@value': './value' },
            },
        }"#
    ).unwrap(),
    resources = memory_resources!(
        "src/test/module.luau" => "return nil",
        "src/test/value/default.luau" => "return nil",
        "src/test/value/init.luau" => "return nil",
        "src/test/init.luau" => "return nil",
        "src/test/folder/lib.luau" => "return nil",
        "src/sub/lib.luau" => "return nil",
        "src/format.luau" => "return nil",
        "project.luau" => "return nil",
        // specific to alias tests
        "src/test/while.luau" => "return nil",
        "src/test/a module.luau" => "return nil",
    ),
    test_file_name = "src/test/runner.luau",
    // alias conversions
    alias_conversion("local module = require('@value')")
        => "local module = require('@value')",
    removed_alias("local module = require('@format')")
        => "local module = require('../format')",
    nested_alias_conversion("local module = require('@value/default')")
        => "local module = require('@value/default')",
    // Relative path conversions
    relative_path_conversion("local module = require('./module')")
        => "local module = require('./module')",
    relative_path_conversion_with_extension("local module = require('./module.luau')")
        => "local module = require('./module')",
    parent_path_conversion("local module = require('../format')")
        => "local module = require('../format')",
    nested_parent_path_conversion("local module = require('../sub/lib')")
        => "local module = require('../sub/lib')",
    double_parent_path_conversion("local module = require('../../project')")
        => "local module = require('../../project')",
    // Init file conversions
    init_file_conversion("local module = require('./init')")
        => "local module = require('.')",
);

test_rule!(
    convert_path_require_to_luau_from_init_module,
    json5::from_str::<Box<dyn Rule>>(
        r#"{
            rule: 'convert_require',
            current: {
                name: 'path',
                sources: { '@value': './value', '@format': '../format' }
            },
            target: {
                name: 'luau',
                aliases: { '@value': './value' },
            },
        }"#
    ).unwrap(),
    resources = memory_resources!(
        "src/test/module.luau" => "return nil",
        "src/test/value/default.luau" => "return nil",
        "src/test/value/init.luau" => "return nil",
        "src/test/folder/lib.luau" => "return nil",
        "src/sub/lib.luau" => "return nil",
        "src/format.luau" => "return nil",
        "project.luau" => "return nil",
    ),
    test_file_name = "src/test/init.luau",
    // alias conversions
    alias_conversion("local module = require('@value')")
        => "local module = require('@value')",
    removed_alias("local module = require('@format')")
        => "local module = require('./format')",
    nested_alias_conversion("local module = require('@value/default')")
        => "local module = require('@value/default')",
    // Relative path conversions
    relative_path_conversion("local module = require('./module')")
        => "local module = require('@self/module')",
    relative_path_conversion_with_extension("local module = require('./module.luau')")
        => "local module = require('@self/module')",
    parent_path_conversion("local module = require('../format')")
        => "local module = require('./format')",
    nested_parent_path_conversion("local module = require('../sub/lib')")
        => "local module = require('./sub/lib')",
    double_parent_path_conversion("local module = require('../../project')")
        => "local module = require('../project')",
);

test_rule!(
    convert_luau_require_to_path,
    json5::from_str::<Box<dyn Rule>>(
        r#"{
            rule: 'convert_require',
            current: {
                name: 'luau',
                sources: { '@value': './value', '@format': '../format' }
            },
            target: {
                name: 'path',
                sources: { '@value': './value' },
            },
        }"#
    ).unwrap(),
    resources = memory_resources!(
        "src/test/module.luau" => "return nil",
        "src/test/value/default.luau" => "return nil",
        "src/test/value/init.luau" => "return nil",
        "src/test/init.luau" => "return nil",
        "src/test/folder/lib.luau" => "return nil",
        "src/sub/lib.luau" => "return nil",
        "src/format.luau" => "return nil",
        "project.luau" => "return nil",
        "/root/lib/name.luau" => "return nil",
        // specific to alias tests
        "src/test/while.luau" => "return nil",
        "src/test/a module.luau" => "return nil",
    ),
    test_file_name = "src/test/runner.luau",
    // alias conversions
    alias_conversion("local module = require('@value')")
        => "local module = require('@value')",
    removed_alias("local module = require('@format')")
        => "local module = require('../format')",
    nested_alias_conversion("local module = require('@value/default')")
        => "local module = require('@value/default')",
    // Relative path conversions
    relative_path_conversion("local module = require('./module')")
        => "local module = require('./module')",
    relative_path_conversion_with_extension("local module = require('./module.luau')")
        => "local module = require('./module')",
    parent_path_conversion("local module = require('../format')")
        => "local module = require('../format')",
    nested_parent_path_conversion("local module = require('../sub/lib')")
        => "local module = require('../sub/lib')",
    double_parent_path_conversion("local module = require('../../project')")
        => "local module = require('../../project')",
    // Absolute path conversions
    absolute_path_lib("local module = require('/root/lib/name.luau')")
        => "local module = require('/root/lib/name')",
    // Init file conversions
    init_file_conversion("local module = require('./init')")
        => "local module = require('.')",
);

test_rule!(
    convert_luau_require_to_path_from_init_module,
    json5::from_str::<Box<dyn Rule>>(
        r#"{
            rule: 'convert_require',
            current: {
                name: 'luau',
                aliases: { '@value': './value', '@format': '../format' }
            },
            target: {
                name: 'path',
                sources: { '@value': './value' },
            },
        }"#
    ).unwrap(),
    resources = memory_resources!(
        "src/test/module.luau" => "return nil",
        "src/test/value/default.luau" => "return nil",
        "src/test/value/init.luau" => "return nil",
        "src/test/folder/lib.luau" => "return nil",
        "src/sub/lib.luau" => "return nil",
        "src/format.luau" => "return nil",
        "project.luau" => "return nil",
        "/root/lib/name.luau" => "return nil",
    ),
    test_file_name = "src/test/init.luau",
    // alias conversions
    alias_conversion("local module = require('@value')")
        => "local module = require('@value')",
    removed_alias("local module = require('@format')")
        => "local module = require('../format')",
    nested_alias_conversion("local module = require('@value/default')")
        => "local module = require('@value/default')",
    // Relative path conversions
    relative_path_conversion("local module = require('@self/module')")
        => "local module = require('./module')",
    relative_path_conversion_with_extension("local module = require('@self/module.luau')")
        => "local module = require('./module')",
    parent_path_conversion("local module = require('./format')")
        => "local module = require('../format')",
    nested_parent_path_conversion("local module = require('./sub/lib')")
        => "local module = require('../sub/lib')",
    double_parent_path_conversion("local module = require('../project')")
        => "local module = require('../../project')",
    // Absolute path conversions
    absolute_path_lib("local module = require('/root/lib/name.luau')")
        => "local module = require('/root/lib/name')",
);

fn process_file(resources: &Resources, file_name: &str) -> String {
    darklua_core::process(resources, Options::new(file_name))
        .unwrap()
        .result()
        .unwrap();

    resources.get(file_name).unwrap()
}

fn expect_file_process(resources: &Resources, file_name: &str, expect_content: &str) {
    pretty_assertions::assert_eq!(process_file(resources, file_name), expect_content);
}

const CONVERT_PATH_TO_ROBLOX_DEFAULT_CONFIG: &str =
    "{ rules: [{ rule: 'convert_require', current: 'path', target: 'roblox' }], generator: \"retain_lines\" }";

#[test]
fn convert_sibling_module_from_init_module() {
    let resources = memory_resources!(
        "src/init.lua" => "local value = require('./value.lua')",
        "src/value.lua" => "return nil",
        ".darklua.json" => CONVERT_PATH_TO_ROBLOX_DEFAULT_CONFIG,
    );
    expect_file_process(
        &resources,
        "src/init.lua",
        "local value = require(script:FindFirstChild('value'))",
    );
}

#[test]
fn convert_sibling_init_module_from_init_module() {
    let resources = memory_resources!(
        "src/init.lua" => "local value = require('./folder/init.lua')",
        "src/folder/init.lua" => "return nil",
        ".darklua.json" => CONVERT_PATH_TO_ROBLOX_DEFAULT_CONFIG,
    );
    expect_file_process(
        &resources,
        "src/init.lua",
        "local value = require(script:FindFirstChild('folder'))",
    );
}

#[test]
fn convert_parent_init_module_from_init_module() {
    let resources = memory_resources!(
        "src/module/init.lua" => "local value = require('../init.lua')",
        "src/init.lua" => "return nil",
        ".darklua.json" => CONVERT_PATH_TO_ROBLOX_DEFAULT_CONFIG,
    );
    expect_file_process(
        &resources,
        "src/module/init.lua",
        "local value = require(script.Parent)",
    );
}

#[test]
fn convert_sibling_module_from_init_module_with_non_luau_extension() {
    let resources = memory_resources!(
        "src/init.lua" => "local value = require('./value.global')",
        "src/value.global.lua" => "return nil",
        ".darklua.json" => CONVERT_PATH_TO_ROBLOX_DEFAULT_CONFIG,
    );
    expect_file_process(
        &resources,
        "src/init.lua",
        "local value = require(script:FindFirstChild('value.global'))",
    );
}

mod luau_to_roblox {
    use super::*;

    const CONVERT_LUAU_TO_ROBLOX_DEFAULT_CONFIG: &str =
        "{ rules: [{ rule: 'convert_require', current: 'luau', target: 'roblox' }], generator: \"retain_lines\" }";

    #[test]
    fn convert_sibling_module_from_init_module() {
        let resources = memory_resources!(
            "src/init.lua" => "local value = require('@self/value.lua')",
            "src/value.lua" => "return nil",
            ".darklua.json" => CONVERT_LUAU_TO_ROBLOX_DEFAULT_CONFIG,
        );
        expect_file_process(
            &resources,
            "src/init.lua",
            "local value = require(script:FindFirstChild('value'))",
        );
    }

    #[test]
    fn convert_sibling_init_module_from_init_module() {
        let resources = memory_resources!(
            "src/init.lua" => "local value = require('@self/folder/init.lua')",
            "src/folder/init.lua" => "return nil",
            ".darklua.json" => CONVERT_LUAU_TO_ROBLOX_DEFAULT_CONFIG,
        );
        expect_file_process(
            &resources,
            "src/init.lua",
            "local value = require(script:FindFirstChild('folder'))",
        );
    }

    #[test]
    fn convert_parent_init_module_from_init_module() {
        let resources = memory_resources!(
            "src/module/init.lua" => "local value = require('./init.lua')",
            "src/init.lua" => "return nil",
            ".darklua.json" => CONVERT_LUAU_TO_ROBLOX_DEFAULT_CONFIG,
        );
        expect_file_process(
            &resources,
            "src/module/init.lua",
            "local value = require(script.Parent)",
        );
    }

    mod luaurc {
        use super::*;

        #[test]
        fn convert_alias_module_from_init_module() {
            let resources = memory_resources!(
                "src/init.lua" => "local value = require('@value')",
                "src/value.lua" => "return nil",
                ".luaurc" => r#"{ "aliases": { "value": "src/value.lua" } }"#,
                ".darklua.json" => CONVERT_LUAU_TO_ROBLOX_DEFAULT_CONFIG,
            );
            expect_file_process(
                &resources,
                "src/init.lua",
                "local value = require(script:FindFirstChild('value'))",
            );
        }

        #[test]
        fn convert_alias_module_from_init_module_with_current_dir() {
            let resources = memory_resources!(
                "src/init.lua" => "local value = require('@value')",
                "src/value.lua" => "return nil",
                ".luaurc" => r#"{ "aliases": { "value": "./src/value.lua" } }"#,
                ".darklua.json" => CONVERT_LUAU_TO_ROBLOX_DEFAULT_CONFIG,
            );
            expect_file_process(
                &resources,
                "src/init.lua",
                "local value = require(script:FindFirstChild('value'))",
            );
        }

        #[test]
        fn convert_folder_alias_module_from_init_module() {
            let resources = memory_resources!(
                "src/init.lua" => "local value = require('@value/default.lua')",
                "src/value/default.lua" => "return nil",
                ".luaurc" => r#"{ "aliases": { "value": "src/value" } }"#,
                ".darklua.json" => CONVERT_LUAU_TO_ROBLOX_DEFAULT_CONFIG,
            );
            expect_file_process(
                &resources,
                "src/init.lua",
                "local value = require(script:FindFirstChild('value'):FindFirstChild('default'))",
            );
        }

        #[test]
        fn convert_folder_alias_module_from_init_module_without_extension() {
            let resources = memory_resources!(
                "src/init.lua" => "local value = require('@value/default')",
                "src/value/default.lua" => "return nil",
                ".luaurc" => r#"{ "aliases": { "value": "src/value" } }"#,
                ".darklua.json" => CONVERT_LUAU_TO_ROBLOX_DEFAULT_CONFIG,
            );
            expect_file_process(
                &resources,
                "src/init.lua",
                "local value = require(script:FindFirstChild('value'):FindFirstChild('default'))",
            );
        }
    }
}

mod luaurc {
    use super::*;

    #[test]
    fn convert_alias_module_from_init_module() {
        let resources = memory_resources!(
            "src/init.lua" => "local value = require('@value')",
            "src/value.lua" => "return nil",
            ".luaurc" => r#"{ "aliases": { "value": "src/value.lua" } }"#,
            ".darklua.json" => CONVERT_PATH_TO_ROBLOX_DEFAULT_CONFIG,
        );
        expect_file_process(
            &resources,
            "src/init.lua",
            "local value = require(script:FindFirstChild('value'))",
        );
    }

    #[test]
    fn convert_alias_module_from_init_module_with_current_dir() {
        let resources = memory_resources!(
            "src/init.lua" => "local value = require('@value')",
            "src/value.lua" => "return nil",
            ".luaurc" => r#"{ "aliases": { "value": "./src/value.lua" } }"#,
            ".darklua.json" => CONVERT_PATH_TO_ROBLOX_DEFAULT_CONFIG,
        );
        expect_file_process(
            &resources,
            "src/init.lua",
            "local value = require(script:FindFirstChild('value'))",
        );
    }

    #[test]
    fn convert_folder_alias_module_from_init_module() {
        let resources = memory_resources!(
            "src/init.lua" => "local value = require('@value/default.lua')",
            "src/value/default.lua" => "return nil",
            ".luaurc" => r#"{ "aliases": { "value": "src/value" } }"#,
            ".darklua.json" => CONVERT_PATH_TO_ROBLOX_DEFAULT_CONFIG,
        );
        expect_file_process(
            &resources,
            "src/init.lua",
            "local value = require(script:FindFirstChild('value'):FindFirstChild('default'))",
        );
    }

    #[test]
    fn convert_folder_alias_module_from_init_module_without_extension() {
        let resources = memory_resources!(
            "src/init.lua" => "local value = require('@value/default')",
            "src/value/default.lua" => "return nil",
            ".luaurc" => r#"{ "aliases": { "value": "src/value" } }"#,
            ".darklua.json" => CONVERT_PATH_TO_ROBLOX_DEFAULT_CONFIG,
        );
        expect_file_process(
            &resources,
            "src/init.lua",
            "local value = require(script:FindFirstChild('value'):FindFirstChild('default'))",
        );
    }

    #[test]
    fn convert_alias_module_from_module_with_multiple_luaurc_files() {
        let resources = memory_resources!(
            "src/value-1.lua" => "return 1",
            "src/value-2.lua" => "return 2",
            "src/value-default.lua" => "return 0",

            "input.lua" => "local value = require('@value')",
            "try-1/input.lua" => "local value = require('@value')",
            "try-2/input.lua" => "local value = require('@value')",

            ".luaurc" => r#"{ "aliases": { "value": "./src/value-default.lua" } }"#,
            "try-1/.luaurc" => r#"{ "aliases": { "value": "../src/value-1.lua" } }"#,
            "try-2/.luaurc" => r#"{ "aliases": { "value": "../src/value-2.lua" } }"#,
            ".darklua.json" => CONVERT_PATH_TO_ROBLOX_DEFAULT_CONFIG,
        );
        expect_file_process(
            &resources,
            "input.lua",
            "local value = require(script.Parent:FindFirstChild('src'):FindFirstChild('value-default'))",
        );
        expect_file_process(
            &resources,
            "try-1/input.lua",
            "local value = require(script.Parent.Parent:FindFirstChild('src'):FindFirstChild('value-1'))",
        );
        expect_file_process(
            &resources,
            "try-2/input.lua",
            "local value = require(script.Parent.Parent:FindFirstChild('src'):FindFirstChild('value-2'))",
        );
    }

    #[test]
    fn convert_alias_inherited_from_parent_luaurc() {
        let resources = memory_resources!(
            "src/types.lua" => "return nil",
            "src/content/def.lua" => "return nil",
            "src/content/input.lua" => "local types = require('@types')\nlocal def = require('@def')",

            ".luaurc" => r#"{ "aliases": { "types": "./src/types.lua" } }"#,
            "src/content/.luaurc" => r#"{ "aliases": { "def": "./def.lua" } }"#,
            ".darklua.json" => CONVERT_PATH_TO_ROBLOX_DEFAULT_CONFIG,
        );
        expect_file_process(
            &resources,
            "src/content/input.lua",
            "local types = require(script.Parent.Parent:FindFirstChild('types'))\nlocal def = require(script.Parent:FindFirstChild('def'))",
        );
    }

    #[test]
    fn convert_alias_inherited_through_multiple_luaurc_levels() {
        let resources = memory_resources!(
            "src/types.lua" => "return nil",
            "src/util.lua" => "return nil",
            "src/a/b/input.lua" => "local types = require('@types')\nlocal util = require('@util')",

            ".luaurc" => r#"{ "aliases": { "types": "./src/types.lua" } }"#,
            "src/a/.luaurc" => r#"{ "aliases": { "util": "../util.lua" } }"#,
            "src/a/b/.luaurc" => r#"{ "aliases": {} }"#,
            ".darklua.json" => CONVERT_PATH_TO_ROBLOX_DEFAULT_CONFIG,
        );
        expect_file_process(
            &resources,
            "src/a/b/input.lua",
            "local types = require(script.Parent.Parent.Parent:FindFirstChild('types'))\nlocal util = require(script.Parent.Parent.Parent:FindFirstChild('util'))",
        );
    }

    #[test]
    fn convert_alias_overridden_by_closest_luaurc_keeps_other_parent_aliases() {
        let resources = memory_resources!(
            "src/types.lua" => "return nil",
            "src/def-default.lua" => "return nil",
            "src/content/def.lua" => "return nil",
            "src/content/input.lua" => "local types = require('@types')\nlocal def = require('@def')",

            ".luaurc" => r#"{ "aliases": { "types": "./src/types.lua", "def": "./src/def-default.lua" } }"#,
            "src/content/.luaurc" => r#"{ "aliases": { "def": "./def.lua" } }"#,
            ".darklua.json" => CONVERT_PATH_TO_ROBLOX_DEFAULT_CONFIG,
        );
        expect_file_process(
            &resources,
            "src/content/input.lua",
            "local types = require(script.Parent.Parent:FindFirstChild('types'))\nlocal def = require(script.Parent:FindFirstChild('def'))",
        );
    }

    mod alias_chains {
        use super::*;

        fn expect_file_process_error(resources: &Resources, file_name: &str, expect_error: &str) {
            let errors = darklua_core::process(resources, Options::new(file_name))
                .unwrap()
                .result()
                .unwrap_err();

            let errors: Vec<_> = errors.into_iter().map(|err| err.to_string()).collect();

            assert!(
                errors.iter().any(|err| err.contains(expect_error)),
                "expected an error containing `{}`, got: {:#?}",
                expect_error,
                errors
            );
        }

        #[test]
        fn convert_alias_bound_to_alias_in_same_luaurc() {
            let resources = memory_resources!(
                "src/lib/value.lua" => "return nil",
                "input.lua" => "local value = require('@lib/value')",

                ".luaurc" => r#"{ "aliases": { "src": "./src", "lib": "@src/lib" } }"#,
                ".darklua.json" => CONVERT_PATH_TO_ROBLOX_DEFAULT_CONFIG,
            );
            expect_file_process(
                &resources,
                "input.lua",
                "local value = require(script.Parent:FindFirstChild('src'):FindFirstChild('lib'):FindFirstChild('value'))",
            );
        }

        #[test]
        fn convert_alias_bound_to_alias_without_sub_path() {
            let resources = memory_resources!(
                "src/value.lua" => "return nil",
                "input.lua" => "local value = require('@root/value')",

                ".luaurc" => r#"{ "aliases": { "src": "./src", "root": "@src" } }"#,
                ".darklua.json" => CONVERT_PATH_TO_ROBLOX_DEFAULT_CONFIG,
            );
            expect_file_process(
                &resources,
                "input.lua",
                "local value = require(script.Parent:FindFirstChild('src'):FindFirstChild('value'))",
            );
        }

        #[test]
        fn convert_alias_chain_with_multiple_steps() {
            let resources = memory_resources!(
                "src/server/modules/core/types.lua" => "return nil",
                "src/server/input.lua" => "local types = require('@core/types')",

                "src/server/.luaurc" => r#"{ "aliases": { "server": ".", "modules": "@server/modules", "core": "@modules/core" } }"#,
                ".darklua.json" => CONVERT_PATH_TO_ROBLOX_DEFAULT_CONFIG,
            );
            expect_file_process(
                &resources,
                "src/server/input.lua",
                "local types = require(script.Parent:FindFirstChild('modules'):FindFirstChild('core'):FindFirstChild('types'))",
            );
        }

        #[test]
        fn convert_alias_bound_to_alias_from_parent_luaurc() {
            let resources = memory_resources!(
                "src/lib/value.lua" => "return nil",
                "src/content/input.lua" => "local value = require('@lib/value')",

                ".luaurc" => r#"{ "aliases": { "src": "./src" } }"#,
                "src/content/.luaurc" => r#"{ "aliases": { "lib": "@src/lib" } }"#,
                ".darklua.json" => CONVERT_PATH_TO_ROBLOX_DEFAULT_CONFIG,
            );
            expect_file_process(
                &resources,
                "src/content/input.lua",
                "local value = require(script.Parent.Parent:FindFirstChild('lib'):FindFirstChild('value'))",
            );
        }

        #[test]
        fn convert_alias_chain_resolved_from_defining_luaurc() {
            // `@modules` is defined in the root configuration file, so its
            // reference to `@server` must not use the override from `src/other`
            let resources = memory_resources!(
                "server/modules/value.lua" => "return nil",
                "src/other/input.lua" => "local value = require('@modules/value')",

                ".luaurc" => r#"{ "aliases": { "server": "./server", "modules": "@server/modules" } }"#,
                "src/other/.luaurc" => r#"{ "aliases": { "server": "./elsewhere" } }"#,
                ".darklua.json" => CONVERT_PATH_TO_ROBLOX_DEFAULT_CONFIG,
            );
            expect_file_process(
                &resources,
                "src/other/input.lua",
                "local value = require(script.Parent.Parent.Parent:FindFirstChild('server'):FindFirstChild('modules'):FindFirstChild('value'))",
            );
        }

        #[test]
        fn error_on_cyclic_alias_chain() {
            let resources = memory_resources!(
                "input.lua" => "local value = require('@a/value')",

                ".luaurc" => r#"{ "aliases": { "a": "@b/x", "b": "@a/y" } }"#,
                ".darklua.json" => CONVERT_PATH_TO_ROBLOX_DEFAULT_CONFIG,
            );
            expect_file_process_error(&resources, "input.lua", "cyclic alias definition");
        }

        #[test]
        fn error_on_self_referencing_alias() {
            let resources = memory_resources!(
                "input.lua" => "local value = require('@a/value')",

                ".luaurc" => r#"{ "aliases": { "a": "@a/sub" } }"#,
                ".darklua.json" => CONVERT_PATH_TO_ROBLOX_DEFAULT_CONFIG,
            );
            expect_file_process_error(&resources, "input.lua", "cyclic alias definition");
        }

        #[test]
        fn error_on_alias_bound_to_unknown_alias() {
            let resources = memory_resources!(
                "input.lua" => "local value = require('@lib/value')",

                ".luaurc" => r#"{ "aliases": { "lib": "@missing/lib" } }"#,
                ".darklua.json" => CONVERT_PATH_TO_ROBLOX_DEFAULT_CONFIG,
            );
            expect_file_process_error(&resources, "input.lua", "unknown alias `@missing`");
        }
    }
}

mod sourcemap {
    use super::*;

    fn snapshot_file_process(resources: &Resources, file_name: &str, snapshot_name: &str) {
        insta::assert_snapshot!(
            snapshot_name,
            process_file(resources, file_name),
            &format!("process `tests/test_cases/sourcemap/{}`", file_name)
        );
    }

    fn get_darklua_config_with_sourcemap(sourcemap_path: &str) -> String {
        format!(
            r#"{{
                generator: 'retain_lines',
                rules: [
                    {{
                        rule: 'convert_require',
                        current: {{
                            name: 'path',
                            sources: {{
                                '@pkg': './Packages'
                            }}
                        }},
                        target: {{
                            name: 'roblox',
                            rojo_sourcemap: '{sourcemap_path}',
                        }}
                    }}
                ]
            }}"#
        )
    }

    fn get_resources_for_sourcemap(datamodel_case: bool, sourcemap_path: &str) -> Resources {
        memory_resources!(
            "src/init.lua" => include_str!("../test_cases/sourcemap/src/init.lua"),
            "src/a.lua" => include_str!("../test_cases/sourcemap/src/a.lua"),
            "src/b.lua" => include_str!("../test_cases/sourcemap/src/b.lua"),
            "src/c.lua" => include_str!("../test_cases/sourcemap/src/c.lua"),

            "src/d/init.lua" => include_str!("../test_cases/sourcemap/src/d/init.lua"),
            "src/d/d1.lua" => include_str!("../test_cases/sourcemap/src/d/d1.lua"),
            "src/d/d2.lua" => include_str!("../test_cases/sourcemap/src/d/d2.lua"),

            "Packages/Package1/init.lua" => include_str!("../test_cases/sourcemap/Packages/Package1/init.lua"),
            "Packages/Package1/value.lua" => include_str!("../test_cases/sourcemap/Packages/Package1/value.lua"),

            "main.server.lua" => include_str!("../test_cases/sourcemap/main.server.lua"),

            ".darklua.json" => get_darklua_config_with_sourcemap(sourcemap_path),
            "sourcemap.json" => if datamodel_case {
                include_str!("../test_cases/sourcemap/place-sourcemap.json")
            } else {
                include_str!("../test_cases/sourcemap/sourcemap.json")
            },
        )
    }

    #[test]
    fn invalid_sourcemap() {
        let resources = memory_resources!(
            "src/init.lua" => "return nil",
            ".darklua.json" => get_darklua_config_with_sourcemap("./sourcemap.json"),
            "sourcemap.json" => "",
        );
        utils::snapshot_file_process_file_errors(&resources, "src/init.lua", "invalid_sourcemap")
    }

    #[test]
    fn convert_sibling_module_from_init_module() {
        snapshot_file_process(
            &get_resources_for_sourcemap(false, "./sourcemap.json"),
            "src/d/init.lua",
            "convert_sibling_module_from_init_module",
        );
    }

    #[test]
    fn convert_sibling_module_from_init_module_with_sourcemap_without_current_dir() {
        snapshot_file_process(
            &get_resources_for_sourcemap(false, "sourcemap.json"),
            "src/d/init.lua",
            "convert_sibling_module_from_init_module",
        );
    }

    #[test]
    fn convert_sibling_module_from_init_module_in_nested_sourcemap() {
        let resources = memory_resources!(
            "parent/src/d/init.lua" => include_str!("../test_cases/sourcemap/src/d/init.lua"),
            "parent/src/d/d1.lua" => include_str!("../test_cases/sourcemap/src/d/d1.lua"),
            "parent/src/d/d2.lua" => include_str!("../test_cases/sourcemap/src/d/d2.lua"),

            ".darklua.json" => r#"{
                generator: 'retain_lines',
                rules: [
                    {
                        rule: 'convert_require',
                        current: 'path',
                        target: {
                            name: 'roblox',
                            rojo_sourcemap: './parent/sourcemap.json',
                        }
                    }
                ]
            }"#,
            "parent/sourcemap.json" => include_str!("../test_cases/sourcemap/sourcemap.json"),
        );
        snapshot_file_process(
            &resources,
            "parent/src/d/init.lua",
            "convert_sibling_module_from_init_module",
        );
    }

    #[test]
    fn in_datamodel_convert_sibling_module_from_init_module() {
        snapshot_file_process(
            &get_resources_for_sourcemap(true, "./sourcemap.json"),
            "src/d/init.lua",
            "convert_sibling_module_from_init_module",
        );
    }

    #[test]
    fn convert_module_from_child_module() {
        snapshot_file_process(
            &get_resources_for_sourcemap(false, "./sourcemap.json"),
            "src/d/d2.lua",
            "convert_module_from_child_module",
        );
    }

    #[test]
    fn in_datamodel_convert_module_from_child_module() {
        snapshot_file_process(
            &get_resources_for_sourcemap(true, "./sourcemap.json"),
            "src/d/d2.lua",
            "convert_module_from_child_module",
        );
    }

    #[test]
    fn convert_multiple_sibling_modules_from_root_init_module() {
        snapshot_file_process(
            &get_resources_for_sourcemap(false, "./sourcemap.json"),
            "src/init.lua",
            "convert_multiple_sibling_modules_from_root_init_module",
        );
    }

    #[test]
    fn in_datamodel_convert_multiple_sibling_modules_from_root_init_module() {
        snapshot_file_process(
            &get_resources_for_sourcemap(true, "./sourcemap.json"),
            "src/init.lua",
            "convert_multiple_sibling_modules_from_root_init_module",
        );
    }

    #[test]
    fn convert_sibling_module_from_sibling_module() {
        expect_file_process(
            &get_resources_for_sourcemap(false, "./sourcemap.json"),
            "src/b.lua",
            "local a = require(script.Parent:FindFirstChild('a'))\n\nreturn a\n",
        );
    }

    #[test]
    fn in_datamodel_convert_sibling_module_from_sibling_module() {
        expect_file_process(
            &get_resources_for_sourcemap(true, "./sourcemap.json"),
            "src/b.lua",
            "local a = require(script.Parent:FindFirstChild('a'))\n\nreturn a\n",
        );
    }

    #[test]
    fn convert_package_module_from_nested_module() {
        snapshot_file_process(
            &get_resources_for_sourcemap(false, "./sourcemap.json"),
            "src/d/d1.lua",
            "convert_package_module_from_nested_module",
        );
    }

    #[test]
    fn in_datamodel_convert_package_module_from_nested_module() {
        snapshot_file_process(
            &get_resources_for_sourcemap(true, "./sourcemap.json"),
            "src/d/d1.lua",
            "convert_package_module_from_nested_module",
        );
    }

    #[test]
    fn convert_nested_package_module_from_sibling_module() {
        snapshot_file_process(
            &get_resources_for_sourcemap(false, "./sourcemap.json"),
            "Packages/Package1/init.lua",
            "convert_nested_package_module_from_sibling_module",
        );
    }

    #[test]
    fn in_datamodel_convert_nested_package_module_from_sibling_module() {
        snapshot_file_process(
            &get_resources_for_sourcemap(true, "./sourcemap.json"),
            "Packages/Package1/init.lua",
            "convert_nested_package_module_from_sibling_module",
        );
    }

    // following tests are only on the DataModel sourcemap case
    #[test]
    fn in_datamodel_convert_module_require_across_service_instance() {
        snapshot_file_process(
            &get_resources_for_sourcemap(true, "./sourcemap.json"),
            "main.server.lua",
            "convert_module_require_across_service_instance",
        );
    }
}

mod luau_to_roblox_with_sourcemap {
    use super::*;

    fn snapshot_file_process(resources: &Resources, file_name: &str, snapshot_name: &str) {
        insta::assert_snapshot!(
            snapshot_name,
            process_file(resources, file_name),
            &format!("process `tests/test_cases/sourcemap_luau/{}`", file_name)
        );
    }

    fn get_darklua_config_with_sourcemap(sourcemap_path: &str) -> String {
        format!(
            r#"{{
                generator: 'retain_lines',
                rules: [
                    {{
                        rule: 'convert_require',
                        current: {{
                            name: 'luau',
                            sources: {{
                                '@pkg': './Packages'
                            }}
                        }},
                        target: {{
                            name: 'roblox',
                            rojo_sourcemap: '{sourcemap_path}',
                        }}
                    }}
                ]
            }}"#
        )
    }

    fn get_resources_for_sourcemap(datamodel_case: bool, sourcemap_path: &str) -> Resources {
        memory_resources!(
            "src/init.lua" => include_str!("../test_cases/sourcemap_luau/src/init.lua"),
            "src/a.lua" => include_str!("../test_cases/sourcemap_luau/src/a.lua"),
            "src/b.lua" => include_str!("../test_cases/sourcemap_luau/src/b.lua"),
            "src/c.lua" => include_str!("../test_cases/sourcemap_luau/src/c.lua"),

            "src/d/init.lua" => include_str!("../test_cases/sourcemap_luau/src/d/init.lua"),
            "src/d/d1.lua" => include_str!("../test_cases/sourcemap_luau/src/d/d1.lua"),
            "src/d/d2.lua" => include_str!("../test_cases/sourcemap_luau/src/d/d2.lua"),

            "Packages/Package1/init.lua" => include_str!("../test_cases/sourcemap_luau/Packages/Package1/init.lua"),
            "Packages/Package1/value.lua" => include_str!("../test_cases/sourcemap_luau/Packages/Package1/value.lua"),

            "main.server.lua" => include_str!("../test_cases/sourcemap_luau/main.server.lua"),

            ".darklua.json" => get_darklua_config_with_sourcemap(sourcemap_path),
            "sourcemap.json" => if datamodel_case {
                include_str!("../test_cases/sourcemap_luau/place-sourcemap.json")
            } else {
                include_str!("../test_cases/sourcemap_luau/sourcemap.json")
            },
        )
    }

    #[test]
    fn invalid_sourcemap() {
        let resources = memory_resources!(
            "src/init.lua" => "return nil",
            ".darklua.json" => get_darklua_config_with_sourcemap("./sourcemap.json"),
            "sourcemap.json" => "",
        );
        utils::snapshot_file_process_file_errors(&resources, "src/init.lua", "invalid_sourcemap")
    }

    #[test]
    fn convert_sibling_module_from_init_module() {
        snapshot_file_process(
            &get_resources_for_sourcemap(false, "./sourcemap.json"),
            "src/d/init.lua",
            "convert_sibling_module_from_init_module",
        );
    }

    #[test]
    fn convert_sibling_module_from_init_module_with_sourcemap_without_current_dir() {
        snapshot_file_process(
            &get_resources_for_sourcemap(false, "sourcemap.json"),
            "src/d/init.lua",
            "convert_sibling_module_from_init_module",
        );
    }

    #[test]
    fn convert_sibling_module_from_init_module_in_nested_sourcemap() {
        let resources = memory_resources!(
            "parent/src/d/init.lua" => include_str!("../test_cases/sourcemap_luau/src/d/init.lua"),
            "parent/src/d/d1.lua" => include_str!("../test_cases/sourcemap_luau/src/d/d1.lua"),
            "parent/src/d/d2.lua" => include_str!("../test_cases/sourcemap_luau/src/d/d2.lua"),

            ".darklua.json" => r#"{
                generator: 'retain_lines',
                rules: [
                    {
                        rule: 'convert_require',
                        current: 'luau',
                        target: {
                            name: 'roblox',
                            rojo_sourcemap: './parent/sourcemap.json',
                        }
                    }
                ]
            }"#,
            "parent/sourcemap.json" => include_str!("../test_cases/sourcemap_luau/sourcemap.json"),
        );
        snapshot_file_process(
            &resources,
            "parent/src/d/init.lua",
            "convert_sibling_module_from_init_module",
        );
    }

    #[test]
    fn in_datamodel_convert_sibling_module_from_init_module() {
        snapshot_file_process(
            &get_resources_for_sourcemap(true, "./sourcemap.json"),
            "src/d/init.lua",
            "convert_sibling_module_from_init_module",
        );
    }

    #[test]
    fn convert_module_from_child_module() {
        snapshot_file_process(
            &get_resources_for_sourcemap(false, "./sourcemap.json"),
            "src/d/d2.lua",
            "convert_module_from_child_module",
        );
    }

    #[test]
    fn in_datamodel_convert_module_from_child_module() {
        snapshot_file_process(
            &get_resources_for_sourcemap(true, "./sourcemap.json"),
            "src/d/d2.lua",
            "convert_module_from_child_module",
        );
    }

    #[test]
    fn convert_multiple_sibling_modules_from_root_init_module() {
        snapshot_file_process(
            &get_resources_for_sourcemap(false, "./sourcemap.json"),
            "src/init.lua",
            "convert_multiple_sibling_modules_from_root_init_module",
        );
    }

    #[test]
    fn in_datamodel_convert_multiple_sibling_modules_from_root_init_module() {
        snapshot_file_process(
            &get_resources_for_sourcemap(true, "./sourcemap.json"),
            "src/init.lua",
            "convert_multiple_sibling_modules_from_root_init_module",
        );
    }

    #[test]
    fn convert_sibling_module_from_sibling_module() {
        expect_file_process(
            &get_resources_for_sourcemap(false, "./sourcemap.json"),
            "src/b.lua",
            "local a = require(script.Parent:FindFirstChild('a'))\n\nreturn a\n",
        );
    }

    #[test]
    fn in_datamodel_convert_sibling_module_from_sibling_module() {
        expect_file_process(
            &get_resources_for_sourcemap(true, "./sourcemap.json"),
            "src/b.lua",
            "local a = require(script.Parent:FindFirstChild('a'))\n\nreturn a\n",
        );
    }

    #[test]
    fn convert_package_module_from_nested_module() {
        snapshot_file_process(
            &get_resources_for_sourcemap(false, "./sourcemap.json"),
            "src/d/d1.lua",
            "convert_package_module_from_nested_module",
        );
    }

    #[test]
    fn in_datamodel_convert_package_module_from_nested_module() {
        snapshot_file_process(
            &get_resources_for_sourcemap(true, "./sourcemap.json"),
            "src/d/d1.lua",
            "convert_package_module_from_nested_module",
        );
    }

    #[test]
    fn convert_nested_package_module_from_sibling_module() {
        snapshot_file_process(
            &get_resources_for_sourcemap(false, "./sourcemap.json"),
            "Packages/Package1/init.lua",
            "convert_nested_package_module_from_sibling_module",
        );
    }

    #[test]
    fn in_datamodel_convert_nested_package_module_from_sibling_module() {
        snapshot_file_process(
            &get_resources_for_sourcemap(true, "./sourcemap.json"),
            "Packages/Package1/init.lua",
            "convert_nested_package_module_from_sibling_module",
        );
    }

    // following tests are only on the DataModel sourcemap case
    #[test]
    fn in_datamodel_convert_module_require_across_service_instance() {
        snapshot_file_process(
            &get_resources_for_sourcemap(true, "./sourcemap.json"),
            "main.server.lua",
            "convert_module_require_across_service_instance",
        );
    }
}
