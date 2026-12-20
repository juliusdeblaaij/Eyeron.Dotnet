using System;
using Newtonsoft.Json;

namespace Eyeron
{
    [JsonConverter(typeof(OptionalJsonConverter))]
    public readonly struct Optional<T>
    {
        private readonly bool hasValue;
        private readonly T value;

        public Optional(T value)
        {
            hasValue = true;
            this.value = value;
        }

        public bool HasValue => hasValue;

        public T Value
        {
            get
            {
                if (!hasValue)
                {
                    throw new InvalidOperationException("The optional value is absent.");
                }

                return value;
            }
        }

        public static Optional<T> None => default;

        public T GetValueOrDefault()
        {
            return hasValue ? value : default;
        }

        public static Optional<T> Some(T value)
        {
            return new Optional<T>(value);
        }
    }

    internal sealed class OptionalJsonConverter : JsonConverter
    {
        public override bool CanConvert(Type objectType)
        {
            return objectType.IsGenericType
                && objectType.GetGenericTypeDefinition() == typeof(Optional<>);
        }

        public override void WriteJson(
            JsonWriter writer,
            object value,
            JsonSerializer serializer)
        {
            if (value == null)
            {
                writer.WriteNull();
                return;
            }

            var optionalType = value.GetType();
            var hasValue = (bool)optionalType
                .GetProperty(nameof(Optional<object>.HasValue))
                .GetValue(value);

            if (!hasValue)
            {
                writer.WriteNull();
                return;
            }

            var optionalValue = optionalType
                .GetProperty(nameof(Optional<object>.Value))
                .GetValue(value);
            serializer.Serialize(writer, optionalValue);
        }

        public override object ReadJson(
            JsonReader reader,
            Type objectType,
            object existingValue,
            JsonSerializer serializer)
        {
            if (reader.TokenType == JsonToken.Null)
            {
                return Activator.CreateInstance(objectType);
            }

            var valueType = objectType.GetGenericArguments()[0];
            var value = serializer.Deserialize(reader, valueType);
            return Activator.CreateInstance(objectType, value);
        }
    }

    public readonly struct Prefix
    {
        public Prefix(string name, string iri)
        {
            Name = name;
            Iri = iri;
        }

        public string Name { get; }
        public string Iri { get; }
    }

    public readonly struct SourceRef
    {
        public SourceRef(string label, ulong line)
        {
            Label = label;
            Line = line;
        }

        public string Label { get; }
        public ulong Line { get; }
    }

    public readonly struct ProofVariableSource
    {
        public ProofVariableSource(string variable, string sourceName)
        {
            Variable = variable;
            SourceName = sourceName;
        }

        public string Variable { get; }
        public string SourceName { get; }
    }

    public readonly struct Literal
    {
        public Literal(
            string text,
            Optional<string> datatype,
            Optional<string> language)
        {
            Text = text;
            Datatype = datatype;
            Language = language;
        }

        public string Text { get; }
        public Optional<string> Datatype { get; }
        public Optional<string> Language { get; }
    }

    public enum TermKind : uint
    {
        Iri,
        Variable,
        Blank,
        Literal,
        List,
        Formula,
    }

    public readonly struct Term
    {
        private Term(
            TermKind kind,
            Optional<string> text,
            Optional<Literal> literal,
            Term[] items,
            Optional<Graph> formula)
        {
            Kind = kind;
            Text = text;
            Literal = literal;
            Items = items ?? Array.Empty<Term>();
            Formula = formula;
        }

        public TermKind Kind { get; }
        public Optional<string> Text { get; }
        public Optional<Literal> Literal { get; }
        public Term[] Items { get; }
        public Optional<Graph> Formula { get; }

        public static Term Iri(string value)
        {
            return new Term(
                TermKind.Iri,
                Optional<string>.Some(value),
                Optional<Literal>.None,
                Array.Empty<Term>(),
                Optional<Graph>.None);
        }

        public static Term Variable(string value)
        {
            return new Term(
                TermKind.Variable,
                Optional<string>.Some(value),
                Optional<Literal>.None,
                Array.Empty<Term>(),
                Optional<Graph>.None);
        }

        public static Term Blank(string value)
        {
            return new Term(
                TermKind.Blank,
                Optional<string>.Some(value),
                Optional<Literal>.None,
                Array.Empty<Term>(),
                Optional<Graph>.None);
        }

        public static Term FromLiteral(Literal literal)
        {
            return new Term(
                TermKind.Literal,
                Optional<string>.None,
                Optional<Literal>.Some(literal),
                Array.Empty<Term>(),
                Optional<Graph>.None);
        }

        public static Term List(Term[] items)
        {
            if (items == null)
            {
                throw new ArgumentNullException(nameof(items));
            }

            return new Term(
                TermKind.List,
                Optional<string>.None,
                Optional<Literal>.None,
                items,
                Optional<Graph>.None);
        }

        public static Term FromFormula(Graph graph)
        {
            return new Term(
                TermKind.Formula,
                Optional<string>.None,
                Optional<Literal>.None,
                Array.Empty<Term>(),
                Optional<Graph>.Some(graph));
        }
    }

    public readonly struct Triple
    {
        public Triple(Term subject, Term predicate, Term objectTerm)
        {
            Subject = subject;
            Predicate = predicate;
            ObjectTerm = objectTerm;
        }

        public Term Subject { get; }
        public Term Predicate { get; }
        public Term ObjectTerm { get; }
    }

    public readonly struct FactSource
    {
        public FactSource(Triple triple, SourceRef source)
        {
            Triple = triple;
            Source = source;
        }

        public Triple Triple { get; }
        public SourceRef Source { get; }
    }

    public readonly struct Graph
    {
        public Graph(string[] universals, string[] existentials, Triple[] triples)
        {
            Universals = universals ?? Array.Empty<string>();
            Existentials = existentials ?? Array.Empty<string>();
            Triples = triples ?? Array.Empty<Triple>();
        }

        public string[] Universals { get; }
        public string[] Existentials { get; }
        public Triple[] Triples { get; }
    }

    public readonly struct Rule
    {
        public Rule(
            Graph premise,
            Graph conclusion,
            bool isForward,
            bool isQuery,
            bool isFuse,
            Optional<SourceRef> source,
            ProofVariableSource[] proofVariableSourceNames)
        {
            Premise = premise;
            Conclusion = conclusion;
            IsForward = isForward;
            IsQuery = isQuery;
            IsFuse = isFuse;
            Source = source;
            ProofVariableSourceNames =
                proofVariableSourceNames ?? Array.Empty<ProofVariableSource>();
        }

        public Graph Premise { get; }
        public Graph Conclusion { get; }
        public bool IsForward { get; }
        public bool IsQuery { get; }
        public bool IsFuse { get; }
        public Optional<SourceRef> Source { get; }
        public ProofVariableSource[] ProofVariableSourceNames { get; }
    }

    public enum CompletionStatus : uint
    {
        Complete = 0,
        Incomplete = 1,
    }

    public enum ReasonerLimit : uint
    {
        Iterations = 0,
        MatchSteps = 1,
        BackwardDepth = 2,
        BackwardSolutionsPerGoal = 3,
        TermSize = 4,
        TermDepth = 5,
        SchedulingSearch = 6,
    }

    public enum ReasonerErrorKind : uint
    {
        ConsistencyCheck = 0,
        UnsupportedBuiltin = 1,
    }

    public readonly struct ReasonerError
    {
        public ReasonerError(
            ReasonerErrorKind kind,
            Optional<string> builtin,
            Triple premise,
            string detail)
        {
            Kind = kind;
            Builtin = builtin;
            Premise = premise;
            Detail = detail;
        }

        public ReasonerErrorKind Kind { get; }
        public Optional<string> Builtin { get; }
        public Triple Premise { get; }
        public string Detail { get; }
    }

    public readonly struct ReasonerStatistics
    {
        public ReasonerStatistics(ulong iterations, ulong matchSteps)
        {
            Iterations = iterations;
            MatchSteps = matchSteps;
        }

        public ulong Iterations { get; }
        public ulong MatchSteps { get; }
    }

    public readonly struct ReasonerBinding
    {
        public ReasonerBinding(string variable, Term value)
        {
            Variable = variable;
            Value = value;
        }

        public string Variable { get; }
        public Term Value { get; }
    }

    public readonly struct DerivedFact
    {
        public DerivedFact(
            Triple fact,
            Rule rule,
            Triple[] premises,
            ReasonerBinding[] bindings)
        {
            Fact = fact;
            Rule = rule;
            Premises = premises ?? Array.Empty<Triple>();
            Bindings = bindings ?? Array.Empty<ReasonerBinding>();
        }

        public Triple Fact { get; }
        public Rule Rule { get; }
        public Triple[] Premises { get; }
        public ReasonerBinding[] Bindings { get; }
    }

    public readonly struct InvalidatedAssumption
    {
        public InvalidatedAssumption(Triple premise, string detail)
        {
            Premise = premise;
            Detail = detail;
        }

        public Triple Premise { get; }
        public string Detail { get; }
    }

    public readonly struct FiredFuse
    {
        public FiredFuse(
            Rule rule,
            Triple[] instance,
            Optional<Triple> contradiction,
            Optional<InvalidatedAssumption> invalidatedAssumption)
        {
            Rule = rule;
            Instance = instance ?? Array.Empty<Triple>();
            Contradiction = contradiction;
            InvalidatedAssumption = invalidatedAssumption;
        }

        public Rule Rule { get; }
        public Triple[] Instance { get; }
        public Optional<Triple> Contradiction { get; }
        public Optional<InvalidatedAssumption> InvalidatedAssumption { get; }
    }

    public readonly struct ReasonResult
    {
        public ReasonResult(
            CompletionStatus status,
            ReasonerLimit[] limitsReached,
            ReasonerError[] errors,
            ReasonerStatistics statistics,
            Triple[] explicitFacts,
            FactSource[] explicitSources,
            Triple[] derived,
            Triple[] closure,
            DerivedFact[] proofs,
            Rule[] rules,
            Optional<FiredFuse> fuse)
        {
            Status = status;
            LimitsReached = limitsReached ?? Array.Empty<ReasonerLimit>();
            Errors = errors ?? Array.Empty<ReasonerError>();
            Statistics = statistics;
            Explicit = explicitFacts ?? Array.Empty<Triple>();
            ExplicitSources = explicitSources ?? Array.Empty<FactSource>();
            Derived = derived ?? Array.Empty<Triple>();
            Closure = closure ?? Array.Empty<Triple>();
            Proofs = proofs ?? Array.Empty<DerivedFact>();
            Rules = rules ?? Array.Empty<Rule>();
            Fuse = fuse;
        }

        public CompletionStatus Status { get; }
        public ReasonerLimit[] LimitsReached { get; }
        public ReasonerError[] Errors { get; }
        public ReasonerStatistics Statistics { get; }
        public Triple[] Explicit { get; }
        public FactSource[] ExplicitSources { get; }
        public Triple[] Derived { get; }
        public Triple[] Closure { get; }
        public DerivedFact[] Proofs { get; }
        public Rule[] Rules { get; }
        public Optional<FiredFuse> Fuse { get; }
        public bool IsComplete => Status == CompletionStatus.Complete;
    }

    public readonly struct Document
    {
        public Document(
            Prefix[] prefixes,
            Optional<string> baseIri,
            Triple[] facts,
            string[] universals,
            string[] existentials,
            FactSource[] factSources,
            Rule[] rules)
            : this(
                prefixes,
                baseIri,
                facts,
                universals,
                existentials,
                factSources,
                rules,
                Array.Empty<ParseError>())
        {
        }

        public Document(
            Prefix[] prefixes,
            Optional<string> baseIri,
            Triple[] facts,
            string[] universals,
            string[] existentials,
            FactSource[] factSources,
            Rule[] rules,
            ParseError[] errors)
        {
            Prefixes = prefixes ?? Array.Empty<Prefix>();
            BaseIri = baseIri;
            Facts = facts ?? Array.Empty<Triple>();
            Universals = universals ?? Array.Empty<string>();
            Existentials = existentials ?? Array.Empty<string>();
            FactSources = factSources ?? Array.Empty<FactSource>();
            Rules = rules ?? Array.Empty<Rule>();
            Errors = errors ?? Array.Empty<ParseError>();
        }

        public Prefix[] Prefixes { get; }
        public Optional<string> BaseIri { get; }
        public Triple[] Facts { get; }
        public string[] Universals { get; }
        public string[] Existentials { get; }
        public FactSource[] FactSources { get; }
        public Rule[] Rules { get; }
        public ParseError[] Errors { get; }
    }

    public readonly struct ParseError
    {
        public ParseError(
            string message,
            Optional<ulong> offset,
            Optional<ulong> line,
            Optional<ulong> column,
            Optional<string> symbol,
            Optional<ulong> length)
        {
            Message = message;
            Offset = offset;
            Line = line;
            Column = column;
            Symbol = symbol;
            Length = length;
        }

        public string Message { get; }
        public Optional<ulong> Offset { get; }
        public Optional<ulong> Line { get; }
        public Optional<ulong> Column { get; }
        public Optional<string> Symbol { get; }
        public Optional<ulong> Length { get; }
    }
}
