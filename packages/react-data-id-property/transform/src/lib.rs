// Config enum, Options struct는 동일
// use chrono::{DateTime, Utc};
// use rand::{prelude::StdRng, Rng, SeedableRng};
use serde::Deserialize;
use swc_atoms::Atom;
use swc_ecma_ast::*;
use swc_ecma_visit::Fold;
use uuid::Uuid;
// use std::thread;
// use thread_id;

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
    pub asTail: bool,
}

pub fn react_apply_trace_id(config: Config) -> impl Fold {
    let property: String = match config.clone() {
        Config::WithOptions(x) => x.property.clone(),
        _ => "data-id".to_string(),
    };

    let asTail: bool = match config {
        Config::WithOptions(x) => x.asTail,
        _ => false,
    };

    TraceIdProperties {
        property: property.into(),
        asTail,
        counter: 0,
    }
}

struct TraceIdProperties {
    property: String,
    asTail: bool,
    counter: u64,
}
impl TraceIdProperties {
    fn get_count(&mut self) -> u64 {
        self.counter += 1;
        self.counter
    }

    // fn get_id(&mut self) -> String {
    //     let now_utc: DateTime<Utc> = Utc::now();
    //     let timestamp_nanos = now_utc.timestamp_nanos_opt().unwrap_or(0);
    //
    //     let mut rng = rand::thread_rng();
    //     let mut r = StdRng::seed_from_u64(self.get_count() +
    // rng.gen_range(1..=100000));     let random_int = r.gen_range(1..=100000);
    //
    //     let tsStr = timestamp_nanos.to_string();
    //     let randomStr = random_int.to_string();
    //
    //     let message = format!("{}_{}_{}", tsStr, randomStr, self.get_count());
    //     message
    // }
}

impl Fold for TraceIdProperties {
    fn fold_jsx_opening_element(&mut self, mut el: JSXOpeningElement) -> JSXOpeningElement {
        let skip = match &el.name {
            JSXElementName::JSXMemberExpr(member) => {
                member
                    .obj
                    .as_ident()
                    .map(|id| id.sym == *"React")
                    .unwrap_or(false)
                    && member.prop.sym == *"Fragment"
            }

            JSXElementName::Ident(id) => id.sym == *"Fragment",

            _ => false,
        };

        if skip {
            return el;
        }

        let uuid = Uuid::new_v4();
        let id = format!("{}_{}", uuid, self.get_count());
        // let id = format!("{}_{}_{}", thread_id::get(), uuid, self.get_count());

        let attr = JSXAttr {
            span: el.span,
            name: JSXAttrName::Ident(Ident {
                span: el.span,
                sym: Atom::from(self.property.clone()),
                optional: false,
            }),
            value: Some(JSXAttrValue::Lit(Lit::Str(Str {
                span: el.span,
                value: Atom::from(id).into(),
                raw: None,
            }))),
        };

        if self.asTail {
            el.attrs.push(JSXAttrOrSpread::JSXAttr(attr));
        } else {
            el.attrs.insert(0, JSXAttrOrSpread::JSXAttr(attr));
        }

        el
    }
}
