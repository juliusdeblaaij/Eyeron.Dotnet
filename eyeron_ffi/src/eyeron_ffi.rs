use eyeron::ast;
use interoptopus::ffi;
use interoptopus::inventory::{Inventory, TypeId};
use interoptopus::lang::meta::{Docs, Emission, FileEmission, Module, Visibility};
use interoptopus::lang::types::{
    Enum, Repr, Type, TypeInfo, TypeKind, Variant, VariantKind, WireIO,
};
use interoptopus::pattern::result::result_to_ffi;
use interoptopus::wire::SerializationError;
use std::io::{Read, Write};

#[ffi(module = "eyeron")]
#[derive(Clone)]
pub struct Prefix {
    pub name: ffi::String,
    pub iri: ffi::String,
}

#[ffi(module = "eyeron")]
#[derive(Clone)]
pub struct SourceRef {
    pub label: ffi::String,
    pub line: u64,
}

#[ffi(module = "eyeron")]
#[derive(Clone)]
pub struct ProofVariableSource {
    pub variable: ffi::String,
    pub source_name: ffi::String,
}

/// Literal payload used by Eyeron terms.
#[ffi(module = "eyeron")]
#[derive(Clone)]
pub struct Literal {
    pub text: ffi::String,
    pub datatype: ffi::Option<ffi::String>,
    pub language: ffi::Option<ffi::String>,
}

/// A recursive Eyeron term with list children owned by the containing term.
///
/// The Interoptopus metadata for this type is implemented manually because the
/// generated metadata recursively visits `Vec<Term>`.
#[repr(u32)]
#[derive(Clone)]
#[allow(dead_code)]
pub enum Term {
    Iri(ffi::String),
    Variable(ffi::String),
    Blank(ffi::String),
    Literal(Literal),
    List(ffi::Vec<Term>),
    Formula(Graph),
}

unsafe impl TypeInfo for Term {
    const WIRE_SAFE: bool = false;
    const RAW_SAFE: bool = true;
    const ASYNC_SAFE: bool = true;
    const SERVICE_SAFE: bool = false;
    const SERVICE_CTOR_SAFE: bool = false;

    fn id() -> TypeId {
        TypeId::new(0xD530_6A4A_1C65_4B86_AEB9_A9A7_FBB2_5C11)
    }

    fn kind() -> TypeKind {
        TypeKind::Enum(Enum {
            variants: vec![
                Variant::new("Iri", VariantKind::Tuple(ffi::String::id())),
                Variant::new("Variable", VariantKind::Tuple(ffi::String::id())),
                Variant::new("Blank", VariantKind::Tuple(ffi::String::id())),
                Variant::new("Literal", VariantKind::Tuple(Literal::id())),
                Variant::new("List", VariantKind::Tuple(ffi::Vec::<Term>::id())),
                Variant::new("Formula", VariantKind::Tuple(Graph::id())),
            ],
            repr: Repr::u32(),
        })
    }

    fn ty() -> Type {
        Type {
            name: "Term".to_string(),
            visibility: Visibility::Public,
            docs: Docs::from_line("A recursively owned Eyeron term."),
            emission: Emission::FileEmission(FileEmission::CustomModule(Module::from_str(
                "eyeron",
            ))),
            kind: Self::kind(),
        }
    }

    fn register(inventory: &mut impl Inventory) {
        inventory.register_type(Self::id(), Self::ty());
    }
}

unsafe impl WireIO for Term {
    fn write(&self, _: &mut impl Write) -> Result<(), SerializationError> {
        unreachable!("Term uses raw FFI marshalling")
    }

    fn read(_: &mut impl Read) -> Result<Self, SerializationError> {
        unreachable!("Term uses raw FFI marshalling")
    }

    fn live_size(&self) -> usize {
        unreachable!("Term uses raw FFI marshalling")
    }
}

#[ffi(module = "eyeron")]
#[derive(Clone)]
pub struct Triple {
    pub subject: Term,
    pub predicate: Term,
    pub object_term: Term,
}

#[ffi(module = "eyeron")]
#[derive(Clone)]
pub struct FactSource {
    pub triple: Triple,
    pub source: SourceRef,
}

#[ffi(module = "eyeron")]
#[derive(Clone)]
pub struct Graph {
    pub universals: ffi::Vec<ffi::String>,
    pub existentials: ffi::Vec<ffi::String>,
    pub triples: ffi::Vec<Triple>,
}

#[ffi(module = "eyeron")]
#[derive(Clone)]
pub struct Rule {
    pub premise: Graph,
    pub conclusion: Graph,
    pub is_forward: ffi::Bool,
    pub is_query: ffi::Bool,
    pub is_fuse: ffi::Bool,
    pub source: ffi::Option<SourceRef>,
    pub proof_var_source_names: ffi::Vec<ProofVariableSource>,
}

/// Document whose terms own recursively nested list children.
#[ffi(module = "eyeron")]
#[derive(Clone)]
pub struct Document {
    pub prefixes: ffi::Vec<Prefix>,
    pub base_iri: ffi::Option<ffi::String>,
    pub facts: ffi::Vec<Triple>,
    pub universals: ffi::Vec<ffi::String>,
    pub existentials: ffi::Vec<ffi::String>,
    pub fact_sources: ffi::Vec<FactSource>,
    pub rules: ffi::Vec<Rule>,
}

/// Parse N3 and return the newly derived triples.
#[ffi(module = "eyeron")]
pub fn reason(input: ffi::CStrPtr) -> ffi::Result<ffi::String, ffi::String> {
    result_to_ffi(|| {
        let input = input
            .as_str()
            .map_err(|_| ffi::String::from("input is not valid UTF-8".to_string()))?;
        eyeron::reason(input)
            .map(ffi::String::from)
            .map_err(|err| ffi::String::from(err.to_string()))
    })
}

/// Parse N3 with recursively owned terms.
#[ffi(module = "eyeron")]
pub fn parse_n3(input: ffi::CStrPtr) -> ffi::Result<Document, ffi::String> {
    parse_to_ffi(input, Document::from)
}

fn parse_to_ffi<T>(
    input: ffi::CStrPtr,
    convert: impl FnOnce(ast::Document) -> T,
) -> ffi::Result<T, ffi::String>
where
    T: TypeInfo,
{
    result_to_ffi(|| {
        let input = input
            .as_str()
            .map_err(|_| ffi::String::from("input is not valid UTF-8".to_string()))?;
        eyeron::parse_n3(input, None)
            .map(convert)
            .map_err(|err| ffi::String::from(err.to_string()))
    })
}

impl From<ast::Document> for Document {
    fn from(document: ast::Document) -> Self {
        Self {
            prefixes: prefixes(document.prefixes),
            base_iri: document.base_iri.map(Into::into).into(),
            facts: document
                .facts
                .into_iter()
                .map(Into::into)
                .collect::<Vec<_>>()
                .into(),
            universals: names(document.universals),
            existentials: names(document.existentials),
            fact_sources: document
                .fact_sources
                .into_iter()
                .map(|(triple, source)| FactSource {
                    triple: triple.into(),
                    source: source.into(),
                })
                .collect::<Vec<_>>()
                .into(),
            rules: document
                .rules
                .into_iter()
                .map(Into::into)
                .collect::<Vec<_>>()
                .into(),
        }
    }
}

fn prefixes(values: std::collections::BTreeMap<String, String>) -> ffi::Vec<Prefix> {
    values
        .into_iter()
        .map(|(name, iri)| Prefix {
            name: name.into(),
            iri: iri.into(),
        })
        .collect::<Vec<_>>()
        .into()
}

fn names(values: std::collections::BTreeSet<ast::Name>) -> ffi::Vec<ffi::String> {
    values
        .into_iter()
        .map(|name| name.to_string().into())
        .collect::<Vec<_>>()
        .into()
}

impl From<ast::Literal> for Literal {
    fn from(literal: ast::Literal) -> Self {
        Self {
            text: literal.value.to_string().into(),
            datatype: literal.datatype.map(|name| name.to_string().into()).into(),
            language: literal.language.map(|name| name.to_string().into()).into(),
        }
    }
}

impl From<ast::Term> for Term {
    fn from(term: ast::Term) -> Self {
        match term {
            ast::Term::Iri(name) => Self::Iri(name.to_string().into()),
            ast::Term::Var(name) => Self::Variable(name.to_string().into()),
            ast::Term::Blank(name) => Self::Blank(name.to_string().into()),
            ast::Term::Literal(literal) => Self::Literal(literal.into()),
            ast::Term::List(items) => {
                Self::List(items.into_iter().map(Term::from).collect::<Vec<_>>().into())
            }
            ast::Term::Formula(graph) => Self::Formula(graph.into()),
        }
    }
}

impl From<ast::Triple> for Triple {
    fn from(triple: ast::Triple) -> Self {
        Self {
            subject: triple.s.into(),
            predicate: triple.p.into(),
            object_term: triple.o.into(),
        }
    }
}

impl From<ast::Graph> for Graph {
    fn from(graph: ast::Graph) -> Self {
        Self {
            universals: names(graph.universals),
            existentials: names(graph.existentials),
            triples: graph
                .triples
                .into_iter()
                .map(Into::into)
                .collect::<Vec<_>>()
                .into(),
        }
    }
}

impl From<ast::Rule> for Rule {
    fn from(rule: ast::Rule) -> Self {
        Self {
            premise: rule.premise.into(),
            conclusion: rule.conclusion.into(),
            is_forward: rule.is_forward.into(),
            is_query: rule.is_query.into(),
            is_fuse: rule.is_fuse.into(),
            source: rule.source.map(SourceRef::from).into(),
            proof_var_source_names: proof_sources(rule.proof_var_source_names),
        }
    }
}

fn proof_sources(
    values: std::collections::BTreeMap<String, String>,
) -> ffi::Vec<ProofVariableSource> {
    values
        .into_iter()
        .map(|(variable, source_name)| ProofVariableSource {
            variable: variable.into(),
            source_name: source_name.into(),
        })
        .collect::<Vec<_>>()
        .into()
}

impl From<ast::SourceRef> for SourceRef {
    fn from(source: ast::SourceRef) -> Self {
        Self {
            label: source.label.into(),
            line: u64::try_from(source.line).unwrap_or(u64::MAX),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Document, Term};

    fn parse(input: &str) -> eyeron::ast::Document {
        eyeron::parse_n3(input, None).unwrap()
    }

    #[test]
    fn recursive_terms_preserve_nested_lists() {
        let document = Document::from(parse(
            "@prefix : <urn:test:>. :subject :predicate (1 (2 3)).",
        ));
        let triple = document.facts.into_vec().pop().unwrap();
        let outer = match triple.object_term {
            Term::List(items) => items.into_vec(),
            _ => panic!("expected outer list"),
        };
        let inner = match &outer[1] {
            Term::List(items) => items.clone().into_vec(),
            _ => panic!("expected nested list"),
        };

        assert_eq!(outer.len(), 2);
        assert_eq!(inner.len(), 2);
    }
}
