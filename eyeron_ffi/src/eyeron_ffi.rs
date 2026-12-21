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
pub struct ParseError {
    pub message: ByteBuffer,
    pub offset: u64,
    pub line: u64,
    pub column: u64,
    pub symbol: ByteBuffer,
    pub length: u64,
    pub has_location: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseErrorSlice {
    pub data: *mut ParseError,
    pub length: u64,
}

impl_ffi_slice!(ParseErrorSlice, ParseError);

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
    pub errors: ParseErrorSlice,
}

#[repr(C)]
pub struct DocumentResult {
    pub status: u8,
    pub value: Document,
    pub error: ByteBuffer,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompletionStatus {
    Complete = 0,
    Incomplete = 1,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReasonerLimit {
    Iterations = 0,
    MatchSteps = 1,
    BackwardDepth = 2,
    BackwardSolutionsPerGoal = 3,
    TermSize = 4,
    TermDepth = 5,
    SchedulingSearch = 6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReasonerLimitSlice {
    pub data: *mut ReasonerLimit,
    pub length: u64,
}

impl_ffi_slice!(ReasonerLimitSlice, ReasonerLimit);

#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReasonerErrorKind {
    ConsistencyCheck = 0,
    UnsupportedBuiltin = 1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReasonerError {
    pub kind: ReasonerErrorKind,
    pub builtin: ByteBuffer,
    pub premise: Triple,
    pub detail: ByteBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReasonerErrorSlice {
    pub data: *mut ReasonerError,
    pub length: u64,
}

impl_ffi_slice!(ReasonerErrorSlice, ReasonerError);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReasonerStatistics {
    pub iterations: u64,
    pub match_steps: u64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReasonerBinding {
    pub variable: ByteBuffer,
    pub value: Term,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReasonerBindingSlice {
    pub data: *mut ReasonerBinding,
    pub length: u64,
}

impl_ffi_slice!(ReasonerBindingSlice, ReasonerBinding);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DerivedFact {
    pub fact: Triple,
    pub rule: Rule,
    pub premises: TripleSlice,
    pub bindings: ReasonerBindingSlice,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DerivedFactSlice {
    pub data: *mut DerivedFact,
    pub length: u64,
}

impl_ffi_slice!(DerivedFactSlice, DerivedFact);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InvalidatedAssumption {
    pub premise: Triple,
    pub detail: ByteBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FiredFuse {
    pub rule: Rule,
    pub instance: TripleSlice,
    pub contradiction: *mut Triple,
    pub invalidated_assumption: *mut InvalidatedAssumption,
}

#[repr(C)]
pub struct ReasonResult {
    pub status: CompletionStatus,
    pub limits_reached: ReasonerLimitSlice,
    pub errors: ReasonerErrorSlice,
    pub statistics: ReasonerStatistics,
    pub explicit: TripleSlice,
    pub explicit_sources: FactSourceSlice,
    pub derived: TripleSlice,
    pub closure: TripleSlice,
    pub proofs: DerivedFactSlice,
    pub rules: RuleSlice,
    pub fuse: *mut FiredFuse,
}

#[repr(C)]
pub struct ReasonResultEnvelope {
    pub status: u8,
    pub value: ReasonResult,
    pub error: ByteBuffer,
}

#[repr(C)]
pub struct PreparedReasonerResult {
    pub status: u8,
    pub value: *mut std::ffi::c_void,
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
            errors: ParseErrorSlice::empty(),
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

impl ReasonResult {
    fn empty() -> Self {
        Self {
            status: CompletionStatus::Complete,
            limits_reached: ReasonerLimitSlice::empty(),
            errors: ReasonerErrorSlice::empty(),
            statistics: ReasonerStatistics {
                iterations: 0,
                match_steps: 0,
            },
            explicit: TripleSlice::empty(),
            explicit_sources: FactSourceSlice::empty(),
            derived: TripleSlice::empty(),
            closure: TripleSlice::empty(),
            proofs: DerivedFactSlice::empty(),
            rules: RuleSlice::empty(),
            fuse: ptr::null_mut(),
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn reason(input: *const u8, input_length: u64) -> ReasonResultEnvelope {
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        parse_input(input, input_length)
            .and_then(|input| {
                let document = if eyeron::is_rdf_message_log(input) {
                    eyeron::parse_rdf_message_log(input, None)
                } else {
                    eyeron::parse_n3(input, None)
                }
                .map_err(|error| error.to_string())?;

                Ok(eyeron::reason_document(
                    &document,
                    &eyeron::ReasonerOptions::default(),
                ))
            })
            .map(ReasonResult::from)
    }));

    match outcome {
        Ok(Ok(value)) => ReasonResultEnvelope {
            status: 0,
            value,
            error: ByteBuffer::empty(),
        },
        Ok(Err(error)) => reason_error(error),
        Err(_) => reason_error("Eyeron panicked while reasoning".to_string()),
    }
}

#[no_mangle]
pub unsafe extern "C" fn reason_result_free(result: ReasonResultEnvelope) {
    destroy_reason_result(result.value);
    drop(result.error.into_vec());
}

#[no_mangle]
pub unsafe extern "C" fn prepared_reasoner_new(
    input: *const u8,
    input_length: u64,
) -> PreparedReasonerResult {
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        parse_input(input, input_length)
            .and_then(|input| eyeron::parse_n3(input, None).map_err(|error| error.to_string()))
            .map(eyeron::PreparedReasoner::new)
    }));

    match outcome {
        Ok(Ok(value)) => PreparedReasonerResult {
            status: 0,
            value: Box::into_raw(Box::new(value)).cast(),
            error: ByteBuffer::empty(),
        },
        Ok(Err(error)) => prepared_reasoner_error(error),
        Err(_) => {
            prepared_reasoner_error("Eyeron panicked while preparing the reasoner".to_string())
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn prepared_reasoner_reason(
    prepared: *mut std::ffi::c_void,
    input: *const u8,
    input_length: u64,
) -> ReasonResultEnvelope {
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        if prepared.is_null() {
            return Err("prepared reasoner handle is null".to_string());
        }

        parse_input(input, input_length)
            .and_then(|input| {
                let document = if eyeron::is_rdf_message_log(input) {
                    eyeron::parse_rdf_message_log(input, None)
                } else {
                    eyeron::parse_n3(input, None)
                }
                .map_err(|error| error.to_string())?;

                if !document.rules.is_empty() {
                    return Err(
                        "prepared reasoner runtime input contains rules; provide rules in the static program"
                            .to_string(),
                    );
                }

                let prepared = &*(prepared as *const eyeron::PreparedReasoner);
                Ok(prepared.reason(&document, &eyeron::ReasonerOptions::default()))
            })
            .map(ReasonResult::from)
    }));

    match outcome {
        Ok(Ok(value)) => ReasonResultEnvelope {
            status: 0,
            value,
            error: ByteBuffer::empty(),
        },
        Ok(Err(error)) => reason_error(error),
        Err(_) => reason_error("Eyeron panicked while reasoning".to_string()),
    }
}

#[no_mangle]
pub unsafe extern "C" fn prepared_reasoner_result_free(result: PreparedReasonerResult) {
    drop(result.error.into_vec());
}

#[no_mangle]
pub unsafe extern "C" fn prepared_reasoner_free(prepared: *mut std::ffi::c_void) {
    if prepared.is_null() {
        return;
    }

    let _ = catch_unwind(AssertUnwindSafe(|| {
        drop(Box::from_raw(prepared.cast::<eyeron::PreparedReasoner>()));
    }));
}

#[no_mangle]
pub unsafe extern "C" fn parse_n3(input: *const u8, input_length: u64) -> DocumentResult {
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        parse_input(input, input_length).map(|input| match eyeron::parse_n3(input, None) {
            Ok(document) => document.into(),
            Err(error) => {
                let mut document = Document::empty();
                document.errors =
                    ParseErrorSlice::from_vec(vec![ParseError::from_error(error, input)]);
                document
            }
        })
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

fn reason_error(error: String) -> ReasonResultEnvelope {
    ReasonResultEnvelope {
        status: 1,
        value: ReasonResult::empty(),
        error: ByteBuffer::from_string(error),
    }
}

fn prepared_reasoner_error(error: String) -> PreparedReasonerResult {
    PreparedReasonerResult {
        status: 1,
        value: ptr::null_mut(),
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

impl ParseError {
    fn from_error(error: eyeron::EyeronError, input: &str) -> Self {
        let location = error
            .offset
            .map(|offset| (offset, line_and_column(input, offset)));
        let symbol = error
            .offset
            .and_then(|offset| offending_symbol(input, offset))
            .unwrap_or_default();

        Self {
            message: ByteBuffer::from_string(error.message),
            offset: location
                .map(|(offset, _)| u64::try_from(offset).unwrap_or(u64::MAX))
                .unwrap_or(0),
            line: location.map(|(_, (line, _))| line).unwrap_or(0),
            column: location.map(|(_, (_, column))| column).unwrap_or(0),
            length: u64::try_from(symbol.chars().count()).unwrap_or(u64::MAX),
            symbol: ByteBuffer::from_string(symbol),
            has_location: u8::from(location.is_some()),
        }
    }
}

fn offending_symbol(input: &str, offset: usize) -> Option<String> {
    if offset > input.len() || !input.is_char_boundary(offset) {
        return None;
    }

    let boundary = eyeron::lexer::lex(input)
        .ok()
        .and_then(|tokens| {
            let token_index = tokens.iter().position(|token| token.offset == offset)?;
            tokens
                .get(token_index + 1)
                .map(|token| token.offset)
                .or(Some(input.len()))
        })
        .unwrap_or_else(|| lexical_symbol_end(input, offset));

    let source = &input[offset..boundary];
    let end = if matches!(source.chars().next(), Some('<' | '"' | '\'')) {
        enclosed_symbol_end(source).unwrap_or(source.len())
    } else {
        word_symbol_end(source)
    };

    Some(source[..end].trim_end().to_string())
}

fn lexical_symbol_end(input: &str, offset: usize) -> usize {
    let source = &input[offset..];
    match source.chars().next() {
        Some('<' | '"' | '\'') => offset + enclosed_symbol_end(source).unwrap_or(source.len()),
        Some(character) if matches!(character, '}' | ']' | ')' | ',' | ';' | '|' | '>') => {
            offset + character.len_utf8()
        }
        _ => offset + word_symbol_end(source),
    }
}

fn word_symbol_end(source: &str) -> usize {
    let mut escaped = false;
    source
        .char_indices()
        .find_map(|(index, character)| {
            if escaped {
                escaped = false;
                return None;
            }
            if character == '\\' {
                escaped = true;
                return None;
            }
            (character == '#' || character.is_whitespace()).then_some(index)
        })
        .unwrap_or(source.len())
}

fn enclosed_symbol_end(source: &str) -> Option<usize> {
    let opener = source.chars().next()?;
    if opener == '<' {
        let mut escaped = false;
        return source
            .char_indices()
            .skip(1)
            .find_map(|(index, character)| {
                if escaped {
                    escaped = false;
                    return None;
                }
                if character == '\\' {
                    escaped = true;
                }
                (character == '>').then_some(index + character.len_utf8())
            });
    }

    let triple = source.starts_with(&format!("{opener}{opener}{opener}"));
    let delimiter_length = if triple { 3 } else { 1 };
    let offset = opener.len_utf8() * delimiter_length;
    let mut escaped = false;
    for (index, character) in source[offset..].char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if character == '\\' {
            escaped = true;
            continue;
        }
        let closing_quote_run = if triple && character == opener {
            source[offset + index..]
                .chars()
                .take_while(|candidate| *candidate == opener)
                .count()
        } else {
            0
        };
        if character == opener && (!triple || closing_quote_run >= 3) {
            let length = if triple {
                closing_quote_run
            } else {
                delimiter_length
            };
            return Some(offset + index + opener.len_utf8() * length);
        }
        if !triple && matches!(character, '\n' | '\r') {
            return Some(offset + index);
        }
    }

    if offset > source.len() {
        None
    } else {
        Some(source.len())
    }
}

fn line_and_column(input: &str, offset: usize) -> (u64, u64) {
    let mut line = 1_u64;
    let mut column = 1_u64;

    for (index, character) in input.char_indices() {
        if index >= offset {
            break;
        }
        if character == '\n' {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
    }

    (line, column)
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
            errors: ParseErrorSlice::empty(),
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

impl From<eyeron::CompletionStatus> for CompletionStatus {
    fn from(value: eyeron::CompletionStatus) -> Self {
        match value {
            eyeron::CompletionStatus::Complete => Self::Complete,
            eyeron::CompletionStatus::Incomplete => Self::Incomplete,
        }
    }
}

impl From<eyeron::ReasonerLimit> for ReasonerLimit {
    fn from(value: eyeron::ReasonerLimit) -> Self {
        match value {
            eyeron::ReasonerLimit::Iterations => Self::Iterations,
            eyeron::ReasonerLimit::MatchSteps => Self::MatchSteps,
            eyeron::ReasonerLimit::BackwardDepth => Self::BackwardDepth,
            eyeron::ReasonerLimit::BackwardSolutionsPerGoal => Self::BackwardSolutionsPerGoal,
            eyeron::ReasonerLimit::TermSize => Self::TermSize,
            eyeron::ReasonerLimit::TermDepth => Self::TermDepth,
            eyeron::ReasonerLimit::SchedulingSearch => Self::SchedulingSearch,
        }
    }
}

impl From<eyeron::ReasonerError> for ReasonerError {
    fn from(value: eyeron::ReasonerError) -> Self {
        match value {
            eyeron::ReasonerError::ConsistencyCheck { premise, detail } => Self {
                kind: ReasonerErrorKind::ConsistencyCheck,
                builtin: ByteBuffer::empty(),
                premise: premise.into(),
                detail: ByteBuffer::from_string(detail),
            },
            eyeron::ReasonerError::UnsupportedBuiltin {
                builtin,
                premise,
                detail,
            } => Self {
                kind: ReasonerErrorKind::UnsupportedBuiltin,
                builtin: ByteBuffer::from_string(builtin),
                premise: premise.into(),
                detail: ByteBuffer::from_string(detail),
            },
        }
    }
}

impl From<eyeron::ReasonerStatistics> for ReasonerStatistics {
    fn from(value: eyeron::ReasonerStatistics) -> Self {
        Self {
            iterations: u64::try_from(value.iterations).unwrap_or(u64::MAX),
            match_steps: u64::try_from(value.match_steps).unwrap_or(u64::MAX),
        }
    }
}

impl From<(ast::Name, ast::Term)> for ReasonerBinding {
    fn from((variable, value): (ast::Name, ast::Term)) -> Self {
        Self {
            variable: ByteBuffer::from_string(variable.to_string()),
            value: value.into(),
        }
    }
}

impl From<eyeron::reasoner::DerivedFact> for DerivedFact {
    fn from(value: eyeron::reasoner::DerivedFact) -> Self {
        Self {
            fact: value.fact.into(),
            rule: (*value.rule).clone().into(),
            premises: TripleSlice::from_vec(value.premises.into_iter().map(Triple::from).collect()),
            bindings: ReasonerBindingSlice::from_vec(
                value
                    .bindings
                    .into_iter()
                    .map(ReasonerBinding::from)
                    .collect(),
            ),
        }
    }
}

impl From<(ast::Triple, String)> for InvalidatedAssumption {
    fn from((premise, detail): (ast::Triple, String)) -> Self {
        Self {
            premise: premise.into(),
            detail: ByteBuffer::from_string(detail),
        }
    }
}

impl From<eyeron::FiredFuse> for FiredFuse {
    fn from(value: eyeron::FiredFuse) -> Self {
        Self {
            rule: value.rule.into(),
            instance: TripleSlice::from_vec(value.instance.into_iter().map(Triple::from).collect()),
            contradiction: value
                .contradiction
                .map(|value| Box::into_raw(Box::new(value.into())))
                .unwrap_or(ptr::null_mut()),
            invalidated_assumption: value
                .invalidated_assumption
                .map(|value| Box::into_raw(Box::new(value.into())))
                .unwrap_or(ptr::null_mut()),
        }
    }
}

impl From<eyeron::ReasonerResult> for ReasonResult {
    fn from(value: eyeron::ReasonerResult) -> Self {
        Self {
            status: value.status.into(),
            limits_reached: ReasonerLimitSlice::from_vec(
                value
                    .limits_reached
                    .into_iter()
                    .map(ReasonerLimit::from)
                    .collect(),
            ),
            errors: ReasonerErrorSlice::from_vec(
                value.errors.into_iter().map(ReasonerError::from).collect(),
            ),
            statistics: value.statistics.into(),
            explicit: TripleSlice::from_vec(value.explicit.into_iter().map(Triple::from).collect()),
            explicit_sources: FactSourceSlice::from_vec(
                value
                    .explicit_sources
                    .into_iter()
                    .map(|(triple, source)| FactSource {
                        triple: triple.into(),
                        source: source.into(),
                    })
                    .collect(),
            ),
            derived: TripleSlice::from_vec(value.derived.into_iter().map(Triple::from).collect()),
            closure: TripleSlice::from_vec(value.closure.into_iter().map(Triple::from).collect()),
            proofs: DerivedFactSlice::from_vec(
                value.proofs.into_iter().map(DerivedFact::from).collect(),
            ),
            rules: RuleSlice::from_vec(value.rules.into_iter().map(Rule::from).collect()),
            fuse: value
                .fuse
                .map(|value| Box::into_raw(Box::new(value.into())))
                .unwrap_or(ptr::null_mut()),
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
        destroy_rule(rule);
    }
    for error in document.errors.into_vec() {
        drop(error.message.into_vec());
        drop(error.symbol.into_vec());
    }
}

unsafe fn destroy_reason_result(value: ReasonResult) {
    drop(value.limits_reached.into_vec());
    for error in value.errors.into_vec() {
        drop(error.builtin.into_vec());
        destroy_triple(error.premise);
        drop(error.detail.into_vec());
    }
    destroy_triples(value.explicit.into_vec());
    for fact_source in value.explicit_sources.into_vec() {
        destroy_triple(fact_source.triple);
        destroy_source_ref(fact_source.source);
    }
    destroy_triples(value.derived.into_vec());
    destroy_triples(value.closure.into_vec());
    for proof in value.proofs.into_vec() {
        destroy_triple(proof.fact);
        destroy_rule(proof.rule);
        destroy_triples(proof.premises.into_vec());
        for binding in proof.bindings.into_vec() {
            drop(binding.variable.into_vec());
            destroy_term(binding.value);
        }
    }
    for rule in value.rules.into_vec() {
        destroy_rule(rule);
    }
    if !value.fuse.is_null() {
        let fuse = *Box::from_raw(value.fuse);
        destroy_rule(fuse.rule);
        destroy_triples(fuse.instance.into_vec());
        if !fuse.contradiction.is_null() {
            destroy_triple(*Box::from_raw(fuse.contradiction));
        }
        if !fuse.invalidated_assumption.is_null() {
            let assumption = *Box::from_raw(fuse.invalidated_assumption);
            destroy_triple(assumption.premise);
            drop(assumption.detail.into_vec());
        }
    }
}

unsafe fn destroy_rule(rule: Rule) {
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
        assert!(unsafe { result.value.errors.as_slice() }.is_empty());
        unsafe { document_result_free(result) };
    }

    #[test]
    fn parse_n3_returns_syntax_errors_in_document() {
        let input = "@prefix ex: <urn:test:>. ex:Alice ex:friend ex:Bob ex:Carol.";
        let result = unsafe { parse_n3(input.as_ptr(), input.len() as u64) };

        assert_eq!(result.status, 0);
        let errors = unsafe { result.value.errors.as_slice() };
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].has_location, 1);
        assert!(errors[0].offset > 0);
        assert_eq!(errors[0].line, 1);
        assert!(errors[0].column > 1);
        let symbol = unsafe { errors[0].symbol.as_slice() };
        assert_eq!(std::str::from_utf8(symbol).unwrap(), "ex:Carol");
        assert_eq!(errors[0].length, 8);
        let message = unsafe { errors[0].message.as_slice() };
        assert!(std::str::from_utf8(message)
            .unwrap()
            .contains("expected Dot"));

        unsafe { document_result_free(result) };
    }

    #[test]
    fn parse_n3_counts_offending_symbol_characters() {
        let input = "@prefix ex: <urn:test:>. ex:a ex:b ex:c ex:é.";
        let result = unsafe { parse_n3(input.as_ptr(), input.len() as u64) };
        let errors = unsafe { result.value.errors.as_slice() };

        assert_eq!(errors.len(), 1);
        assert_eq!(
            std::str::from_utf8(unsafe { errors[0].symbol.as_slice() }).unwrap(),
            "ex:é"
        );
        assert_eq!(errors[0].length, 4);

        unsafe { document_result_free(result) };
    }

    #[test]
    fn offending_symbol_preserves_escaped_delimiters() {
        let input = r#"ex:a\#b next"#;
        assert_eq!(offending_symbol(input, 0).unwrap(), r#"ex:a\#b"#);
    }

    #[test]
    fn offending_symbol_preserves_extra_long_string_quotes() {
        let input = "\"\"\"text\"\"\"\" next";
        assert_eq!(offending_symbol(input, 0).unwrap(), "\"\"\"text\"\"\"\"");
    }

    #[test]
    fn parse_n3_returns_empty_symbol_at_eof() {
        let input = "@prefix ex: <urn:test:>. ex:a ex:b ex:c";
        let result = unsafe { parse_n3(input.as_ptr(), input.len() as u64) };
        let errors = unsafe { result.value.errors.as_slice() };

        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].offset, input.len() as u64);
        assert!(unsafe { errors[0].symbol.as_slice() }.is_empty());
        assert_eq!(errors[0].length, 0);

        unsafe { document_result_free(result) };
    }

    #[test]
    fn parse_n3_returns_lexically_invalid_symbol() {
        let input = "\"unterminated";
        let result = unsafe { parse_n3(input.as_ptr(), input.len() as u64) };
        let errors = unsafe { result.value.errors.as_slice() };

        assert_eq!(errors.len(), 1);
        assert_eq!(
            std::str::from_utf8(unsafe { errors[0].symbol.as_slice() }).unwrap(),
            input
        );
        assert_eq!(errors[0].length, 13);

        unsafe { document_result_free(result) };
    }

    #[test]
    fn reason_exports_structured_result() {
        let input = r#"
            @prefix : <http://example.org/socrates#>.
            :Socrates a :Human.
            :Human rdfs:subClassOf :Mortal.
            { ?S a ?A. ?A rdfs:subClassOf ?B. } => { ?S a ?B. }.
        "#;
        let result = unsafe { reason(input.as_ptr(), input.len() as u64) };
        assert_eq!(result.status, 0);
        assert_eq!(result.value.status, CompletionStatus::Complete);
        assert!(result.value.fuse.is_null());
        let explicit = unsafe { result.value.explicit.as_slice() };
        let derived = unsafe { result.value.derived.as_slice() };
        let closure = unsafe { result.value.closure.as_slice() };
        assert_eq!(explicit.len(), 2);
        assert_eq!(derived.len(), 1);
        assert_eq!(closure.len(), 3);
        unsafe { reason_result_free(result) };
    }

    #[test]
    fn prepared_reasoner_reuses_static_program_for_independent_batches() {
        let program = r#"
            @prefix : <urn:test:>.
            :policy :enabled true.
            { ?entity :input ?value. :policy :enabled true. } =>
                { ?entity :output ?value. }.
            { ?entity :output ?value. } log:query
                { ?entity :output ?value. }.
        "#;
        let prepared = unsafe { prepared_reasoner_new(program.as_ptr(), program.len() as u64) };
        assert_eq!(prepared.status, 0);
        let handle = prepared.value;
        unsafe { prepared_reasoner_result_free(prepared) };

        let first_input = "@prefix : <urn:test:>. :first :input 1.";
        let first = unsafe {
            prepared_reasoner_reason(handle, first_input.as_ptr(), first_input.len() as u64)
        };
        assert_eq!(first.status, 0);
        let first_derived = unsafe { first.value.derived.as_slice() };
        assert_eq!(first_derived.len(), 1);
        assert_eq!(
            std::str::from_utf8(unsafe { first_derived[0].subject.text.as_slice() }).unwrap(),
            "urn:test:first"
        );
        unsafe { reason_result_free(first) };

        let second_input = "@prefix : <urn:test:>. :second :input 2.";
        let second = unsafe {
            prepared_reasoner_reason(handle, second_input.as_ptr(), second_input.len() as u64)
        };
        assert_eq!(second.status, 0);
        let second_derived = unsafe { second.value.derived.as_slice() };
        assert_eq!(second_derived.len(), 1);
        assert_eq!(
            std::str::from_utf8(unsafe { second_derived[0].subject.text.as_slice() }).unwrap(),
            "urn:test:second"
        );
        unsafe { reason_result_free(second) };
        unsafe { prepared_reasoner_free(handle) };
    }

    #[test]
    fn prepared_reasoner_reports_invalid_input_without_creating_a_handle() {
        let input = "\"unterminated";
        let result = unsafe { prepared_reasoner_new(input.as_ptr(), input.len() as u64) };

        assert_eq!(result.status, 1);
        assert!(result.value.is_null());
        assert!(!unsafe { result.error.as_slice() }.is_empty());
        unsafe { prepared_reasoner_result_free(result) };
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
