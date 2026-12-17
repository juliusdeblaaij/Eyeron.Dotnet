use eyeron::ast;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ByteBuffer {
    pub data: *mut u8,
    pub length: u64,
    pub present: u8,
}

impl ByteBuffer {
    const fn empty() -> Self {
        Self {
            data: ptr::null_mut(),
            length: 0,
            present: 0,
        }
    }

    fn from_string(value: String) -> Self {
        Self::from_vec(value.into_bytes())
    }

    fn from_vec(value: Vec<u8>) -> Self {
        let length = u64::try_from(value.len()).expect("buffer length exceeds the FFI ABI");
        if value.is_empty() {
            return Self {
                data: ptr::null_mut(),
                length,
                present: 1,
            };
        }

        let mut boxed = value.into_boxed_slice();
        let data = boxed.as_mut_ptr();
        Box::leak(boxed);
        Self {
            data,
            length,
            present: 1,
        }
    }

    unsafe fn into_vec(self) -> Vec<u8> {
        if self.data.is_null() {
            return Vec::new();
        }

        let length = usize::try_from(self.length).expect("buffer length does not fit in usize");
        let slice = ptr::slice_from_raw_parts_mut(self.data, length);
        Box::from_raw(slice).into_vec()
    }

    #[cfg(test)]
    unsafe fn as_slice(&self) -> &[u8] {
        if self.data.is_null() {
            return &[];
        }

        let length = usize::try_from(self.length).expect("buffer length does not fit in usize");
        std::slice::from_raw_parts(self.data, length)
    }
}

macro_rules! impl_ffi_slice {
    ($name:ident, $element:ty) => {
        impl $name {
            const fn empty() -> Self {
                Self {
                    data: ptr::null_mut(),
                    length: 0,
                }
            }

            fn from_vec(value: Vec<$element>) -> Self {
                if value.is_empty() {
                    return Self::empty();
                }

                let length = u64::try_from(value.len()).expect("slice length exceeds the FFI ABI");
                let mut boxed = value.into_boxed_slice();
                let data = boxed.as_mut_ptr();
                Box::leak(boxed);
                Self { data, length }
            }

            unsafe fn into_vec(self) -> Vec<$element> {
                if self.data.is_null() {
                    return Vec::new();
                }

                let length =
                    usize::try_from(self.length).expect("slice length does not fit in usize");
                let slice = ptr::slice_from_raw_parts_mut(self.data, length);
                Box::from_raw(slice).into_vec()
            }

            #[cfg(test)]
            #[allow(dead_code)]
            unsafe fn as_slice(&self) -> &[$element] {
                if self.data.is_null() {
                    return &[];
                }

                let length =
                    usize::try_from(self.length).expect("slice length does not fit in usize");
                std::slice::from_raw_parts(self.data, length)
            }
        }
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Prefix {
    pub name: ByteBuffer,
    pub iri: ByteBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrefixSlice {
    pub data: *mut Prefix,
    pub length: u64,
}

impl_ffi_slice!(PrefixSlice, Prefix);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceRef {
    pub label: ByteBuffer,
    pub line: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProofVariableSource {
    pub variable: ByteBuffer,
    pub source_name: ByteBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProofVariableSourceSlice {
    pub data: *mut ProofVariableSource,
    pub length: u64,
}

impl_ffi_slice!(ProofVariableSourceSlice, ProofVariableSource);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Literal {
    pub text: ByteBuffer,
    pub datatype: ByteBuffer,
    pub language: ByteBuffer,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TermKind {
    Iri = 0,
    Variable = 1,
    Blank = 2,
    Literal = 3,
    List = 4,
    Formula = 5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Term {
    pub kind: TermKind,
    pub text: ByteBuffer,
    pub literal: *mut Literal,
    pub list: TermSlice,
    pub formula: *mut Graph,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TermSlice {
    pub data: *mut Term,
    pub length: u64,
}

impl_ffi_slice!(TermSlice, Term);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringSlice {
    pub data: *mut ByteBuffer,
    pub length: u64,
}

impl_ffi_slice!(StringSlice, ByteBuffer);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Triple {
    pub subject: Term,
    pub predicate: Term,
    pub object_term: Term,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TripleSlice {
    pub data: *mut Triple,
    pub length: u64,
}

impl_ffi_slice!(TripleSlice, Triple);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactSource {
    pub triple: Triple,
    pub source: SourceRef,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FactSourceSlice {
    pub data: *mut FactSource,
    pub length: u64,
}

impl_ffi_slice!(FactSourceSlice, FactSource);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Graph {
    pub universals: StringSlice,
    pub existentials: StringSlice,
    pub triples: TripleSlice,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Rule {
    pub premise: Graph,
    pub conclusion: Graph,
    pub is_forward: u8,
    pub is_query: u8,
    pub is_fuse: u8,
    pub source: *mut SourceRef,
    pub proof_var_source_names: ProofVariableSourceSlice,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RuleSlice {
    pub data: *mut Rule,
    pub length: u64,
}

impl_ffi_slice!(RuleSlice, Rule);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Document {
    pub prefixes: PrefixSlice,
    pub base_iri: ByteBuffer,
    pub facts: TripleSlice,
    pub universals: StringSlice,
    pub existentials: StringSlice,
    pub fact_sources: FactSourceSlice,
    pub rules: RuleSlice,
}

#[repr(C)]
pub struct StringResult {
    pub status: u8,
    pub value: ByteBuffer,
    pub error: ByteBuffer,
}

#[repr(C)]
pub struct DocumentResult {
    pub status: u8,
    pub value: Document,
    pub error: ByteBuffer,
}

impl Document {
    fn empty() -> Self {
        Self {
            prefixes: PrefixSlice::empty(),
            base_iri: ByteBuffer::empty(),
            facts: TripleSlice::empty(),
            universals: StringSlice::empty(),
            existentials: StringSlice::empty(),
            fact_sources: FactSourceSlice::empty(),
            rules: RuleSlice::empty(),
        }
    }
}

impl Term {
    fn empty(kind: TermKind) -> Self {
        Self {
            kind,
            text: ByteBuffer::empty(),
            literal: ptr::null_mut(),
            list: TermSlice::empty(),
            formula: ptr::null_mut(),
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn reason(input: *const u8, input_length: u64) -> StringResult {
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        parse_input(input, input_length)
            .and_then(|input| eyeron::reason(input).map_err(|error| error.to_string()))
    }));

    match outcome {
        Ok(Ok(value)) => StringResult {
            status: 0,
            value: ByteBuffer::from_string(value),
            error: ByteBuffer::empty(),
        },
        Ok(Err(error)) => string_error(error),
        Err(_) => string_error("Eyeron panicked while reasoning".to_string()),
    }
}

#[no_mangle]
pub unsafe extern "C" fn reason_result_free(result: StringResult) {
    drop(result.value.into_vec());
    drop(result.error.into_vec());
}

#[no_mangle]
pub unsafe extern "C" fn parse_n3(input: *const u8, input_length: u64) -> DocumentResult {
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        parse_input(input, input_length)
            .and_then(|input| eyeron::parse_n3(input, None).map_err(|error| error.to_string()))
            .map(Document::from)
    }));

    match outcome {
        Ok(Ok(value)) => DocumentResult {
            status: 0,
            value,
            error: ByteBuffer::empty(),
        },
        Ok(Err(error)) => document_error(error),
        Err(_) => document_error("Eyeron panicked while parsing".to_string()),
    }
}

#[no_mangle]
pub unsafe extern "C" fn document_result_free(result: DocumentResult) {
    destroy_document(result.value);
    drop(result.error.into_vec());
}

unsafe fn parse_input<'a>(input: *const u8, length: u64) -> Result<&'a str, String> {
    if length == 0 {
        if input.is_null() {
            return Ok("");
        }
        return std::str::from_utf8(std::slice::from_raw_parts(input, 0))
            .map_err(|_| "input is not valid UTF-8".to_string());
    }

    if input.is_null() {
        return Err("input pointer is null while input length is non-zero".to_string());
    }

    let length = usize::try_from(length).map_err(|_| "input length does not fit in usize")?;
    std::str::from_utf8(std::slice::from_raw_parts(input, length))
        .map_err(|_| "input is not valid UTF-8".to_string())
}

fn string_error(error: String) -> StringResult {
    StringResult {
        status: 1,
        value: ByteBuffer::empty(),
        error: ByteBuffer::from_string(error),
    }
}

fn document_error(error: String) -> DocumentResult {
    DocumentResult {
        status: 1,
        value: Document::empty(),
        error: ByteBuffer::from_string(error),
    }
}

impl From<ast::Document> for Document {
    fn from(document: ast::Document) -> Self {
        Self {
            prefixes: PrefixSlice::from_vec(
                document
                    .prefixes
                    .into_iter()
                    .map(|(name, iri)| Prefix {
                        name: ByteBuffer::from_string(name),
                        iri: ByteBuffer::from_string(iri),
                    })
                    .collect(),
            ),
            base_iri: document
                .base_iri
                .map(|value| ByteBuffer::from_string(value.into()))
                .unwrap_or_else(ByteBuffer::empty),
            facts: TripleSlice::from_vec(document.facts.into_iter().map(Triple::from).collect()),
            universals: names(document.universals),
            existentials: names(document.existentials),
            fact_sources: FactSourceSlice::from_vec(
                document
                    .fact_sources
                    .into_iter()
                    .map(|(triple, source)| FactSource {
                        triple: triple.into(),
                        source: source.into(),
                    })
                    .collect(),
            ),
            rules: RuleSlice::from_vec(document.rules.into_iter().map(Rule::from).collect()),
        }
    }
}

fn names(values: std::collections::BTreeSet<ast::Name>) -> StringSlice {
    StringSlice::from_vec(
        values
            .into_iter()
            .map(|name| ByteBuffer::from_string(name.to_string()))
            .collect(),
    )
}

impl From<ast::Literal> for Literal {
    fn from(literal: ast::Literal) -> Self {
        Self {
            text: ByteBuffer::from_string(literal.value.to_string()),
            datatype: literal
                .datatype
                .map(|name| ByteBuffer::from_string(name.to_string()))
                .unwrap_or_else(ByteBuffer::empty),
            language: literal
                .language
                .map(|name| ByteBuffer::from_string(name.to_string()))
                .unwrap_or_else(ByteBuffer::empty),
        }
    }
}

impl From<ast::Term> for Term {
    fn from(term: ast::Term) -> Self {
        match term {
            ast::Term::Iri(name) => {
                let mut term = Self::empty(TermKind::Iri);
                term.text = ByteBuffer::from_string(name.to_string());
                term
            }
            ast::Term::Var(name) => {
                let mut term = Self::empty(TermKind::Variable);
                term.text = ByteBuffer::from_string(name.to_string());
                term
            }
            ast::Term::Blank(name) => {
                let mut term = Self::empty(TermKind::Blank);
                term.text = ByteBuffer::from_string(name.to_string());
                term
            }
            ast::Term::Literal(literal) => {
                let mut term = Self::empty(TermKind::Literal);
                term.literal = Box::into_raw(Box::new(literal.into()));
                term
            }
            ast::Term::List(items) => {
                let mut term = Self::empty(TermKind::List);
                term.list = TermSlice::from_vec(items.into_iter().map(Term::from).collect());
                term
            }
            ast::Term::Formula(graph) => {
                let mut term = Self::empty(TermKind::Formula);
                term.formula = Box::into_raw(Box::new(graph.into()));
                term
            }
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
            triples: TripleSlice::from_vec(graph.triples.into_iter().map(Triple::from).collect()),
        }
    }
}

impl From<ast::Rule> for Rule {
    fn from(rule: ast::Rule) -> Self {
        Self {
            premise: rule.premise.into(),
            conclusion: rule.conclusion.into(),
            is_forward: u8::from(rule.is_forward),
            is_query: u8::from(rule.is_query),
            is_fuse: u8::from(rule.is_fuse),
            source: rule
                .source
                .map(|source| Box::into_raw(Box::new(source.into())))
                .unwrap_or(ptr::null_mut()),
            proof_var_source_names: ProofVariableSourceSlice::from_vec(
                rule.proof_var_source_names
                    .into_iter()
                    .map(|(variable, source_name)| ProofVariableSource {
                        variable: ByteBuffer::from_string(variable),
                        source_name: ByteBuffer::from_string(source_name),
                    })
                    .collect(),
            ),
        }
    }
}

impl From<ast::SourceRef> for SourceRef {
    fn from(source: ast::SourceRef) -> Self {
        Self {
            label: ByteBuffer::from_string(source.label),
            line: u64::try_from(source.line).unwrap_or(u64::MAX),
        }
    }
}

unsafe fn destroy_document(document: Document) {
    for prefix in document.prefixes.into_vec() {
        drop(prefix.name.into_vec());
        drop(prefix.iri.into_vec());
    }
    drop(document.base_iri.into_vec());
    destroy_triples(document.facts.into_vec());
    destroy_strings(document.universals.into_vec());
    destroy_strings(document.existentials.into_vec());
    for fact_source in document.fact_sources.into_vec() {
        destroy_triple(fact_source.triple);
        destroy_source_ref(fact_source.source);
    }
    for rule in document.rules.into_vec() {
        destroy_graph(rule.premise);
        destroy_graph(rule.conclusion);
        if !rule.source.is_null() {
            destroy_source_ref(*Box::from_raw(rule.source));
        }
        for source in rule.proof_var_source_names.into_vec() {
            drop(source.variable.into_vec());
            drop(source.source_name.into_vec());
        }
    }
}

unsafe fn destroy_strings(values: Vec<ByteBuffer>) {
    for value in values {
        drop(value.into_vec());
    }
}

unsafe fn destroy_triples(values: Vec<Triple>) {
    for triple in values {
        destroy_triple(triple);
    }
}

unsafe fn destroy_triple(triple: Triple) {
    destroy_term(triple.subject);
    destroy_term(triple.predicate);
    destroy_term(triple.object_term);
}

unsafe fn destroy_term(term: Term) {
    drop(term.text.into_vec());
    if !term.literal.is_null() {
        let literal = *Box::from_raw(term.literal);
        drop(literal.text.into_vec());
        drop(literal.datatype.into_vec());
        drop(literal.language.into_vec());
    }
    for child in term.list.into_vec() {
        destroy_term(child);
    }
    if !term.formula.is_null() {
        destroy_graph(*Box::from_raw(term.formula));
    }
}

unsafe fn destroy_graph(graph: Graph) {
    destroy_strings(graph.universals.into_vec());
    destroy_strings(graph.existentials.into_vec());
    destroy_triples(graph.triples.into_vec());
}

unsafe fn destroy_source_ref(source: SourceRef) {
    drop(source.label.into_vec());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn present_empty_string_remains_distinct_from_absent() {
        let present = ByteBuffer::from_string(String::new());
        let absent = ByteBuffer::empty();

        assert_eq!(present.present, 1);
        assert_eq!(present.length, 0);
        assert_eq!(absent.present, 0);
        unsafe {
            drop(present.into_vec());
            drop(absent.into_vec());
        }
    }

    #[test]
    fn recursive_terms_preserve_nested_lists() {
        let document = eyeron::parse_n3(
            "@prefix : <urn:test:>. :subject :predicate (1 (2 3)).",
            None,
        )
        .unwrap();
        let document = Document::from(document);
        let facts = unsafe { document.facts.as_slice() };
        let triple = &facts[0];
        let outer = unsafe { triple.object_term.list.as_slice() };
        assert_eq!(outer.len(), 2);
        let inner = unsafe { outer[1].list.as_slice() };
        assert_eq!(inner.len(), 2);
        unsafe { destroy_document(document) };
    }

    #[test]
    fn parse_n3_exports_and_releases_nested_document() {
        let input = "@prefix : <urn:test:>. :subject :predicate (1 (2 3)).";
        let result = unsafe { parse_n3(input.as_ptr(), input.len() as u64) };
        assert_eq!(result.status, 0);
        let facts = unsafe { result.value.facts.as_slice() };
        let outer = unsafe { facts[0].object_term.list.as_slice() };
        assert_eq!(outer.len(), 2);
        unsafe { document_result_free(result) };
    }

    #[test]
    fn invalid_utf8_returns_an_owned_error() {
        let input = [0xff_u8];
        let result = unsafe { parse_n3(input.as_ptr(), input.len() as u64) };
        assert_eq!(result.status, 1);
        let error = unsafe { result.error.as_slice() };
        assert!(std::str::from_utf8(error).unwrap().contains("UTF-8"));
        unsafe { document_result_free(result) };
    }
}
