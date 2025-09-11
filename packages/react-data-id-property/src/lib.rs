#![allow(clippy::not_unsafe_ptr_arg_deref)]
use swc_core::{
    ecma::{ast::Program, visit::FoldWith},
    plugin::{plugin_transform, proxies::TransformPluginProgramMetadata},
};

#[plugin_transform]
fn swc_plugin(program: Program, data: TransformPluginProgramMetadata) -> Program {
    let config = serde_json::from_str::<Option<react_data_id_property::Config>>(
        &data
            .get_transform_plugin_config()
            .expect("failed to get plugin config for react-data-id-property"),
    )
    .expect("invalid packages")
    .unwrap_or(react_data_id_property::Config::All(true));

    program.fold_with(&mut react_data_id_property::react_apply_trace_id(config))
}
