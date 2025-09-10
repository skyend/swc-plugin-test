use serde::Deserialize;
use swc_atoms::Atom;
use swc_ecma_ast::*;
use swc_ecma_visit::{Fold, VisitMutWith}; // Fold만 필요
// Config enum, Options struct는 동일

#[derive(Clone, Debug, Deserialize)]
#[serde(untagged)]
pub enum Config {
    All(bool),
    WithOptions(Options),
}

impl Config {
    pub fn truthy(&self) -> bool {
        match self {
            Config::All(b) => *b,
            Config::WithOptions(_) => true,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Options {
    #[serde(default)]
    pub property: String,
}

pub fn react_apply_trace_id() -> impl Fold {
    // let property: String = match config {
    //     Config::WithOptions(x) => x.property.clone(),
    //     _ => "".to_string(),
    // };

    TraceIdProperties { property: "data-cdp-id".parse().unwrap(), counter: 0 }
}

struct TraceIdProperties {
    property: String,
    counter: u32,
}

impl TraceIdProperties {
    fn get_count(&mut self) -> u32 {
        self.counter += 1;
        self.counter
    }
}

impl Fold for TraceIdProperties {
    fn fold_jsx_opening_element(
        &mut self,
        mut el: JSXOpeningElement,
    ) -> JSXOpeningElement {
        let attr = JSXAttr {
            span: el.span,
            name: JSXAttrName::Ident(Ident {
                span: el.span,
                sym: Atom::from(self.property.clone()),
                optional: false,
            }),
            value: Some(JSXAttrValue::Lit(Lit::Str(Str {
                span: el.span,
                value: Atom::from(self.get_count().to_string()).into(),
                raw: None,
            }))),
        };

        el.attrs.push(JSXAttrOrSpread::JSXAttr(attr));
        el
    }
}

// use serde::Deserialize;
// use swc_ecma_ast::*;
// use swc_ecma_visit::{fold_pass, noop_fold_type, Fold, FoldWith};
// use swc_atoms::Atom;
// use crate::Config::WithOptions;
//
// #[derive(Clone, Debug, Deserialize)]
// #[serde(untagged)]
// pub enum Config {
//     All(bool),
//     WithOptions(Options),
// }
//
// impl Config {
//     pub fn truthy(&self) -> bool {
//         match self {
//             Config::All(b) => *b,
//             Config::WithOptions(_) => true,
//         }
//     }
// }
//
// #[derive(Clone, Debug, Deserialize)]
// pub struct Options {
//     #[serde(default)]
//     pub property: String,
// }
//
//
// pub fn react_apply_trace_id(config: Config) -> impl Pass {
//     let property: String = match config {  WithOptions(x) => x.property.clone(),
//         _ => { "".parse().unwrap() }
//     };
//
//
//     fold_pass(TraceIdProperties { property: property, counter: 0 })
// }
//
// struct TraceIdProperties {
//     property: String,
//     counter: u32,
// }
//
// impl TraceIdProperties {
//     fn should_remove_property(&self, name: &str) -> bool {
// //         self.property.iter().any(|p| p.is_match(name))
//         true
//     }
//
//
//     fn getCount(&mut self) -> u32 {
//         self.counter = self.counter + 1;
//         self.counter
//     }
// }
//
// impl Fold for TraceIdProperties {
//     noop_fold_type!();
//
//     fn fold_jsx_opening_element(
//         &mut self,
//         mut el: JSXOpeningElement,
//     ) -> JSXOpeningElement {
//         let attr = JSXAttrOrSpread::JSXAttr(JSXAttr {
//             span: el.span,
//             name: JSXAttrName::Ident(IdentName::new(Atom::from(self.property.clone()), el.span)),
//             value: Some(JSXAttrValue::Lit(Lit::Str(Str::from(self.getCount().to_string())))),
//         });
//         el.attrs.push(JSXAttrOrSpread::from(attr));
//
//
//         el.fold_children_with(self)
//     }
//
// }
//
