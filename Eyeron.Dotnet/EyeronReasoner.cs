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
        private static readonly Encoding Utf8 = new UTF8Encoding(
            encoderShouldEmitUTF8Identifier: false,
            throwOnInvalidBytes: true);

        public static unsafe string Reason(string input)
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
                    return RequiredString(result.value, "reason result");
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
                ConvertRules(value.rules));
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
                var value = slice.data[index];
                result[index] = new Rule(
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

            return result;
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

        private static unsafe void ThrowIfError(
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
