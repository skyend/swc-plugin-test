use swc_ecma_ast::Program;
use swc_ecma_visit::FoldWith;
use swc_core::plugin::{plugin_transform, proxies::TransformPluginProgramMetadata};

use react_data_id_property::{Config, react_apply_trace_id};

#[plugin_transform]
pub fn process(program: Program, metadata: TransformPluginProgramMetadata) -> Program {
    // let config = serde_json::from_str::<Option<Config>>(config_json)
    //     .expect("invalid config json")
    //     .unwrap_or(Config::All(true));

    // react_apply_trace_id(config) 가 Fold 구현체를 반환함
    program.fold_with(&mut react_apply_trace_id())
}

// #![allow(clippy::not_unsafe_ptr_arg_deref)]
// use swc_core::{
//     ecma::ast::Program,
//     plugin::{plugin_transform, proxies::TransformPluginProgramMetadata},
// };
//
// #[plugin_transform]
// fn swc_plugin(program: Program, data: TransformPluginProgramMetadata) -> Program {
//     let config = serde_json::from_str::<Option<react_data_id_property::Config>>(
//         &data
//             .get_transform_plugin_config()
//             .expect("failed to get plugin config for react-remove-properties"),
//     )
//     .expect("invalid packages")
//     .unwrap_or(react_data_id_property::Config::All(true));
//
//
//     program.apply(react_data_id_property::react_apply_trace_id(config))
// }
