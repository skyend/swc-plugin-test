use serde::Deserialize;
use swc_atoms::Atom;
use swc_ecma_ast::*;
use swc_ecma_visit::Fold; // Fold만 필요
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
}

impl Fold for TraceIdProperties {
    fn fold_jsx_opening_element(&mut self, mut el: JSXOpeningElement) -> JSXOpeningElement {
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

        if self.asTail {
            el.attrs.push(JSXAttrOrSpread::JSXAttr(attr));
        } else {
            el.attrs.insert(0, JSXAttrOrSpread::JSXAttr(attr));
        }

        el
    }
}
