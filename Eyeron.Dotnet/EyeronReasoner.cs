using System;
using System.Runtime.InteropServices;
using System.Text;

namespace Eyeron
{
    public sealed class EyeronException : Exception
    {
        public EyeronException(string message)
            : base(message)
        {
        }
    }

    public static class EyeronReasoner
    {
        internal static readonly Encoding Utf8 = new UTF8Encoding(
            encoderShouldEmitUTF8Identifier: false,
            throwOnInvalidBytes: true);

        public static PreparedReasoner Prepare(string program)
        {
            if (program == null)
            {
                throw new ArgumentNullException(nameof(program));
            }

            return PrepareUtf8(Utf8.GetBytes(program));
        }

        public static unsafe PreparedReasoner PrepareUtf8(byte[] program)
        {
            if (program == null)
            {
                throw new ArgumentNullException(nameof(program));
            }

            fixed (byte* inputPointer = program)
            {
                var result = Interop.NativeMethods.prepared_reasoner_new(
                    inputPointer,
                    checked((ulong)program.Length));
                try
                {
                    ThrowIfError(result.status, result.error);
                    if (result.value == null)
                    {
                        throw new InvalidOperationException(
                            "Native prepared reasoner returned a null handle.");
                    }

                    return new PreparedReasoner((IntPtr)result.value);
                }
                finally
                {
                    Interop.NativeMethods.prepared_reasoner_result_free(result);
                }
            }
        }

        public static unsafe ReasonResult Reason(string input)
        {
            if (input == null)
            {
                throw new ArgumentNullException(nameof(input));
            }

            var bytes = Utf8.GetBytes(input);
            fixed (byte* inputPointer = bytes)
            {
                var result = Interop.NativeMethods.reason(
                    inputPointer,
                    checked((ulong)bytes.Length));

                try
                {
                    ThrowIfError(result.status, result.error);
                    return ConvertReasonResult(result.value);
                }
                finally
                {
                    Interop.NativeMethods.reason_result_free(result);
                }
            }
        }

        public static unsafe Document ParseN3(string input)
        {
            if (input == null)
            {
                throw new ArgumentNullException(nameof(input));
            }

            var bytes = Utf8.GetBytes(input);
            fixed (byte* inputPointer = bytes)
            {
                var result = Interop.NativeMethods.parse_n3(
                    inputPointer,
                    checked((ulong)bytes.Length));

                try
                {
                    ThrowIfError(result.status, result.error);
                    return ConvertDocument(result.value);
                }
                finally
                {
                    Interop.NativeMethods.document_result_free(result);
                }
            }
        }

        private static unsafe Document ConvertDocument(Interop.Document value)
        {
            return new Document(
                ConvertPrefixes(value.prefixes),
                OptionalString(value.base_iri),
                ConvertTriples(value.facts),
                ConvertStrings(value.universals),
                ConvertStrings(value.existentials),
                ConvertFactSources(value.fact_sources),
                ConvertRules(value.rules),
                ConvertParseErrors(value.errors));
        }

        private static unsafe ParseError[] ConvertParseErrors(
            Interop.ParseErrorSlice slice)
        {
            var result = new ParseError[checked((int)slice.length)];
            for (var index = 0; index < result.Length; index++)
            {
                var error = slice.data[index];
                var hasLocation = error.has_location != 0;
                result[index] = new ParseError(
                    DecodeString(error.message),
                    hasLocation
                        ? Optional<ulong>.Some(error.offset)
                        : Optional<ulong>.None,
                    hasLocation
                        ? Optional<ulong>.Some(error.line)
                        : Optional<ulong>.None,
                    hasLocation
                        ? Optional<ulong>.Some(error.column)
                        : Optional<ulong>.None,
                    hasLocation
                        ? Optional<string>.Some(DecodeString(error.symbol))
                        : Optional<string>.None,
                    hasLocation
                        ? Optional<ulong>.Some(error.length)
                        : Optional<ulong>.None);
            }

            return result;
        }

        internal static unsafe ReasonResult ConvertReasonResult(Interop.ReasonResult value)
        {
            return new ReasonResult(
                ConvertCompletionStatus(value.status),
                ConvertReasonerLimits(value.limits_reached),
                ConvertReasonerErrors(value.errors),
                new ReasonerStatistics(
                    value.statistics.iterations,
                    value.statistics.match_steps),
                ConvertTriples(value.@explicit),
                ConvertFactSources(value.explicit_sources),
                ConvertTriples(value.derived),
                ConvertTriples(value.closure),
                ConvertDerivedFacts(value.proofs),
                ConvertRules(value.rules),
                value.fuse == null
                    ? Optional<FiredFuse>.None
                    : Optional<FiredFuse>.Some(ConvertFiredFuse(*value.fuse)));
        }

        private static CompletionStatus ConvertCompletionStatus(
            Interop.CompletionStatus value)
        {
            switch (value)
            {
                case Interop.CompletionStatus.Complete:
                    return CompletionStatus.Complete;
                case Interop.CompletionStatus.Incomplete:
                    return CompletionStatus.Incomplete;
                default:
                    throw new InvalidOperationException(
                        "Native reason result has an unknown completion status: "
                        + value
                        + ".");
            }
        }

        private static unsafe ReasonerLimit[] ConvertReasonerLimits(
            Interop.ReasonerLimitSlice slice)
        {
            ValidateSlice(slice.data == null, slice.length, nameof(slice));
            var result = new ReasonerLimit[checked((int)slice.length)];
            for (var index = 0; index < result.Length; index++)
            {
                switch (slice.data[index])
                {
                    case Interop.ReasonerLimit.Iterations:
                        result[index] = ReasonerLimit.Iterations;
                        break;
                    case Interop.ReasonerLimit.MatchSteps:
                        result[index] = ReasonerLimit.MatchSteps;
                        break;
                    case Interop.ReasonerLimit.BackwardDepth:
                        result[index] = ReasonerLimit.BackwardDepth;
                        break;
                    case Interop.ReasonerLimit.BackwardSolutionsPerGoal:
                        result[index] = ReasonerLimit.BackwardSolutionsPerGoal;
                        break;
                    case Interop.ReasonerLimit.TermSize:
                        result[index] = ReasonerLimit.TermSize;
                        break;
                    case Interop.ReasonerLimit.TermDepth:
                        result[index] = ReasonerLimit.TermDepth;
                        break;
                    case Interop.ReasonerLimit.SchedulingSearch:
                        result[index] = ReasonerLimit.SchedulingSearch;
                        break;
                    default:
                        throw new InvalidOperationException(
                            "Native reason result has an unknown limit: "
                            + slice.data[index]
                            + ".");
                }
            }

            return result;
        }

        private static unsafe ReasonerError[] ConvertReasonerErrors(
            Interop.ReasonerErrorSlice slice)
        {
            ValidateSlice(slice.data == null, slice.length, nameof(slice));
            var result = new ReasonerError[checked((int)slice.length)];
            for (var index = 0; index < result.Length; index++)
            {
                var value = slice.data[index];
                ReasonerErrorKind kind;
                switch (value.kind)
                {
                    case Interop.ReasonerErrorKind.ConsistencyCheck:
                        kind = ReasonerErrorKind.ConsistencyCheck;
                        break;
                    case Interop.ReasonerErrorKind.UnsupportedBuiltin:
                        kind = ReasonerErrorKind.UnsupportedBuiltin;
                        break;
                    default:
                        throw new InvalidOperationException(
                            "Native reasoner error has an unknown kind: "
                            + value.kind
                            + ".");
                }

                result[index] = new ReasonerError(
                    kind,
                    OptionalString(value.builtin),
                    ConvertTriple(value.premise),
                    RequiredString(value.detail, "reasoner error detail"));
            }

            return result;
        }

        private static unsafe DerivedFact[] ConvertDerivedFacts(
            Interop.DerivedFactSlice slice)
        {
            ValidateSlice(slice.data == null, slice.length, nameof(slice));
            var result = new DerivedFact[checked((int)slice.length)];
            for (var index = 0; index < result.Length; index++)
            {
                var value = slice.data[index];
                result[index] = new DerivedFact(
                    ConvertTriple(value.fact),
                    ConvertRule(value.rule),
                    ConvertTriples(value.premises),
                    ConvertReasonerBindings(value.bindings));
            }

            return result;
        }

        private static unsafe ReasonerBinding[] ConvertReasonerBindings(
            Interop.ReasonerBindingSlice slice)
        {
            ValidateSlice(slice.data == null, slice.length, nameof(slice));
            var result = new ReasonerBinding[checked((int)slice.length)];
            for (var index = 0; index < result.Length; index++)
            {
                var value = slice.data[index];
                result[index] = new ReasonerBinding(
                    RequiredString(value.variable, "reasoner binding variable"),
                    ConvertTerm(value.value));
            }

            return result;
        }

        private static unsafe FiredFuse ConvertFiredFuse(Interop.FiredFuse value)
        {
            return new FiredFuse(
                ConvertRule(value.rule),
                ConvertTriples(value.instance),
                value.contradiction == null
                    ? Optional<Triple>.None
                    : Optional<Triple>.Some(ConvertTriple(*value.contradiction)),
                value.invalidated_assumption == null
                    ? Optional<InvalidatedAssumption>.None
                    : Optional<InvalidatedAssumption>.Some(
                        ConvertInvalidatedAssumption(*value.invalidated_assumption)));
        }

        private static unsafe InvalidatedAssumption ConvertInvalidatedAssumption(
            Interop.InvalidatedAssumption value)
        {
            return new InvalidatedAssumption(
                ConvertTriple(value.premise),
                RequiredString(value.detail, "invalidated assumption detail"));
        }

        private static unsafe Prefix[] ConvertPrefixes(Interop.PrefixSlice slice)
        {
            ValidateSlice(slice.data == null, slice.length, nameof(slice));
            var result = new Prefix[checked((int)slice.length)];
            for (var index = 0; index < result.Length; index++)
            {
                var value = slice.data[index];
                result[index] = new Prefix(
                    RequiredString(value.name, "prefix name"),
                    RequiredString(value.iri, "prefix IRI"));
            }

            return result;
        }

        private static unsafe SourceRef ConvertSourceRef(Interop.SourceRef value)
        {
            return new SourceRef(RequiredString(value.label, "source label"), value.line);
        }

        private static unsafe Literal ConvertLiteral(Interop.Literal value)
        {
            return new Literal(
                RequiredString(value.text, "literal text"),
                OptionalString(value.datatype),
                OptionalString(value.language));
        }

        private static unsafe Term ConvertTerm(Interop.Term value)
        {
            switch (value.kind)
            {
                case Interop.TermKind.Iri:
                    return Term.Iri(RequiredString(value.text, "IRI term"));
                case Interop.TermKind.Variable:
                    return Term.Variable(RequiredString(value.text, "variable term"));
                case Interop.TermKind.Blank:
                    return Term.Blank(RequiredString(value.text, "blank term"));
                case Interop.TermKind.Literal:
                    if (value.literal == null)
                    {
                        throw new InvalidOperationException(
                            "Native literal term has no literal payload.");
                    }

                    return Term.FromLiteral(ConvertLiteral(*value.literal));
                case Interop.TermKind.List:
                    return Term.List(ConvertTerms(value.list));
                case Interop.TermKind.Formula:
                    if (value.formula == null)
                    {
                        throw new InvalidOperationException(
                            "Native formula term has no graph payload.");
                    }

                    return Term.FromFormula(ConvertGraph(*value.formula));
                default:
                    throw new InvalidOperationException(
                        "Native term has an unknown kind: " + value.kind + ".");
            }
        }

        private static unsafe Term[] ConvertTerms(Interop.TermSlice slice)
        {
            ValidateSlice(slice.data == null, slice.length, nameof(slice));
            var result = new Term[checked((int)slice.length)];
            for (var index = 0; index < result.Length; index++)
            {
                result[index] = ConvertTerm(slice.data[index]);
            }

            return result;
        }

        private static unsafe Triple ConvertTriple(Interop.Triple value)
        {
            return new Triple(
                ConvertTerm(value.subject),
                ConvertTerm(value.predicate),
                ConvertTerm(value.object_term));
        }

        private static unsafe Triple[] ConvertTriples(Interop.TripleSlice slice)
        {
            ValidateSlice(slice.data == null, slice.length, nameof(slice));
            var result = new Triple[checked((int)slice.length)];
            for (var index = 0; index < result.Length; index++)
            {
                result[index] = ConvertTriple(slice.data[index]);
            }

            return result;
        }

        private static unsafe FactSource[] ConvertFactSources(Interop.FactSourceSlice slice)
        {
            ValidateSlice(slice.data == null, slice.length, nameof(slice));
            var result = new FactSource[checked((int)slice.length)];
            for (var index = 0; index < result.Length; index++)
            {
                var value = slice.data[index];
                result[index] = new FactSource(
                    ConvertTriple(value.triple),
                    ConvertSourceRef(value.source));
            }

            return result;
        }

        private static unsafe Graph ConvertGraph(Interop.Graph value)
        {
            return new Graph(
                ConvertStrings(value.universals),
                ConvertStrings(value.existentials),
                ConvertTriples(value.triples));
        }

        private static unsafe Rule[] ConvertRules(Interop.RuleSlice slice)
        {
            ValidateSlice(slice.data == null, slice.length, nameof(slice));
            var result = new Rule[checked((int)slice.length)];
            for (var index = 0; index < result.Length; index++)
            {
                result[index] = ConvertRule(slice.data[index]);
            }

            return result;
        }

        private static unsafe Rule ConvertRule(Interop.Rule value)
        {
            return new Rule(
                ConvertGraph(value.premise),
                ConvertGraph(value.conclusion),
                value.is_forward != 0,
                value.is_query != 0,
                value.is_fuse != 0,
                value.source == null
                    ? Optional<SourceRef>.None
                    : Optional<SourceRef>.Some(ConvertSourceRef(*value.source)),
                ConvertProofVariableSources(value.proof_var_source_names));
        }

        private static unsafe ProofVariableSource[] ConvertProofVariableSources(
            Interop.ProofVariableSourceSlice slice)
        {
            ValidateSlice(slice.data == null, slice.length, nameof(slice));
            var result = new ProofVariableSource[checked((int)slice.length)];
            for (var index = 0; index < result.Length; index++)
            {
                var value = slice.data[index];
                result[index] = new ProofVariableSource(
                    RequiredString(value.variable, "proof variable"),
                    RequiredString(value.source_name, "proof variable source"));
            }

            return result;
        }

        private static unsafe string[] ConvertStrings(Interop.StringSlice slice)
        {
            ValidateSlice(slice.data == null, slice.length, nameof(slice));
            var result = new string[checked((int)slice.length)];
            for (var index = 0; index < result.Length; index++)
            {
                result[index] = RequiredString(slice.data[index], "string collection item");
            }

            return result;
        }

        private static unsafe Optional<string> OptionalString(Interop.ByteBuffer buffer)
        {
            return buffer.present == 0
                ? Optional<string>.None
                : Optional<string>.Some(DecodeString(buffer));
        }

        private static unsafe string RequiredString(
            Interop.ByteBuffer buffer,
            string description)
        {
            if (buffer.present == 0)
            {
                throw new InvalidOperationException(
                    "Native " + description + " is unexpectedly absent.");
            }

            return DecodeString(buffer);
        }

        private static unsafe string DecodeString(Interop.ByteBuffer buffer)
        {
            if (buffer.length == 0)
            {
                return string.Empty;
            }

            if (buffer.data == null || buffer.length > int.MaxValue)
            {
                throw new InvalidOperationException("Native string buffer is invalid.");
            }

            var bytes = new byte[checked((int)buffer.length)];
            Marshal.Copy((IntPtr)buffer.data, bytes, 0, bytes.Length);
            return Utf8.GetString(bytes);
        }

        internal static unsafe void ThrowIfError(
            byte status,
            Interop.ByteBuffer error)
        {
            if (status == 0)
            {
                return;
            }

            var message = error.present == 0
                ? "The native Eyeron operation failed."
                : DecodeString(error);
            throw new EyeronException(message);
        }

        private static void ValidateSlice(bool dataIsNull, ulong length, string name)
        {
            if (length > int.MaxValue)
            {
                throw new InvalidOperationException(
                    "Native slice " + name + " is too large for a managed array.");
            }

            if (dataIsNull && length != 0)
            {
                throw new InvalidOperationException(
                    "Native slice " + name + " has a null data pointer.");
            }
        }
    }
}
