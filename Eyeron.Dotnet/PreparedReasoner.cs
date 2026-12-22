using System;
using System.Runtime.InteropServices;
using System.Text;
using Microsoft.Win32.SafeHandles;

namespace Eyeron
{
    public sealed class PreparedReasoner : IDisposable
    {
        private readonly PreparedReasonerSafeHandle _handle;

        internal PreparedReasoner(IntPtr handle)
        {
            _handle = new PreparedReasonerSafeHandle(handle);
        }

        public ReasonResult Reason(string input)
        {
            if (input == null)
            {
                throw new ArgumentNullException(nameof(input));
            }

            return ReasonUtf8(EyeronReasoner.Utf8.GetBytes(input));
        }

        public ReasonResult Reason(Triple[] triples, Prefix[] prefixes)
        {
            if (triples == null)
            {
                throw new ArgumentNullException(nameof(triples));
            }

            if (prefixes == null)
            {
                throw new ArgumentNullException(nameof(prefixes));
            }

            var input = new StringBuilder();
            foreach (var prefix in prefixes)
            {
                AppendPrefix(input, prefix);
            }

            foreach (var triple in triples)
            {
                AppendTriple(input, triple, prefixes);
            }

            return Reason(input.ToString());
        }

        public unsafe ReasonResult ReasonUtf8(byte[] input)
        {
            if (input == null)
            {
                throw new ArgumentNullException(nameof(input));
            }

            var success = false;
            _handle.DangerousAddRef(ref success);
            try
            {
                fixed (byte* inputPointer = input)
                {
                    var result = Interop.NativeMethods.prepared_reasoner_reason(
                        (void*)_handle.DangerousGetHandle(),
                        inputPointer,
                        checked((ulong)input.Length));
                    try
                    {
                        EyeronReasoner.ThrowIfError(result.status, result.error);
                        return EyeronReasoner.ConvertReasonResult(result.value);
                    }
                    finally
                    {
                        Interop.NativeMethods.reason_result_free(result);
                    }
                }
            }
            finally
            {
                if (success)
                {
                    _handle.DangerousRelease();
                }
            }
        }

        public void Dispose()
        {
            _handle.Dispose();
        }

        private static void AppendPrefix(StringBuilder input, Prefix prefix)
        {
            if (prefix.Name == null)
            {
                throw new ArgumentException("A prefix name cannot be null.", "prefixes");
            }

            if (prefix.Iri == null)
            {
                throw new ArgumentException("A prefix IRI cannot be null.", "prefixes");
            }

            input.Append("@prefix ")
                .Append(prefix.Name)
                .Append(": <");
            AppendEscapedIri(input, prefix.Iri);
            input.Append(">.\n");
        }

        private static void AppendTriple(
            StringBuilder input,
            Triple triple,
            Prefix[] prefixes)
        {
            AppendTerm(input, triple.Subject, prefixes);
            input.Append(' ');
            AppendTerm(input, triple.Predicate, prefixes);
            input.Append(' ');
            AppendTerm(input, triple.ObjectTerm, prefixes);
            input.Append(".\n");
        }

        private static void AppendTerm(
            StringBuilder input,
            Term term,
            Prefix[] prefixes)
        {
            switch (term.Kind)
            {
                case TermKind.Iri:
                    AppendIri(input, RequiredTermText(term, "IRI"), prefixes);
                    break;
                case TermKind.Variable:
                    AppendVariable(input, RequiredTermText(term, "variable"));
                    break;
                case TermKind.Blank:
                    input.Append("_:")
                        .Append(RequiredIdentifier(term, "blank node"));
                    break;
                case TermKind.Literal:
                    AppendLiteral(input, term, prefixes);
                    break;
                case TermKind.List:
                    input.Append('(');
                    foreach (var item in term.Items)
                    {
                        input.Append(' ');
                        AppendTerm(input, item, prefixes);
                    }

                    input.Append(" )");
                    break;
                case TermKind.Formula:
                    if (!term.Formula.HasValue)
                    {
                        throw new ArgumentException(
                            "A formula term must contain a graph.",
                            "triples");
                    }

                    AppendGraph(input, term.Formula.Value, prefixes);
                    break;
                default:
                    throw new ArgumentOutOfRangeException(
                        "triples",
                        term.Kind,
                        "The triple contains an unknown term kind.");
            }
        }

        private static void AppendLiteral(
            StringBuilder input,
            Term term,
            Prefix[] prefixes)
        {
            if (!term.Literal.HasValue)
            {
                throw new ArgumentException(
                    "A literal term must contain a literal value.",
                    "triples");
            }

            var literal = term.Literal.Value;
            if (literal.Text == null)
            {
                throw new ArgumentException(
                    "A literal value cannot be null.",
                    "triples");
            }

            if (literal.Datatype.HasValue && literal.Language.HasValue)
            {
                throw new ArgumentException(
                    "A literal cannot have both a datatype and a language.",
                    "triples");
            }

            input.Append('"');
            AppendEscapedLiteral(input, literal.Text);
            input.Append('"');

            if (literal.Datatype.HasValue)
            {
                if (literal.Datatype.Value == null)
                {
                    throw new ArgumentException(
                        "A literal datatype cannot be null.",
                        "triples");
                }

                input.Append("^^");
                AppendIri(input, literal.Datatype.Value, prefixes);
            }
            else if (literal.Language.HasValue)
            {
                if (literal.Language.Value == null)
                {
                    throw new ArgumentException(
                        "A literal language cannot be null.",
                        "triples");
                }

                input.Append('@').Append(literal.Language.Value);
            }
        }

        private static void AppendGraph(
            StringBuilder input,
            Graph graph,
            Prefix[] prefixes)
        {
            input.Append("{ ");
            foreach (var universal in graph.Universals ?? Array.Empty<string>())
            {
                input.Append("@forAll ");
                AppendVariable(input, universal);
                input.Append(". ");
            }

            foreach (var existential in graph.Existentials ?? Array.Empty<string>())
            {
                input.Append("@forSome ");
                AppendVariable(input, existential);
                input.Append(". ");
            }

            foreach (var triple in graph.Triples ?? Array.Empty<Triple>())
            {
                AppendTriple(input, triple, prefixes);
            }

            input.Append('}');
        }

        private static void AppendVariable(StringBuilder input, string value)
        {
            if (value == null)
            {
                throw new ArgumentException("A variable name cannot be null.", "triples");
            }

            if (value.StartsWith("?", StringComparison.Ordinal))
            {
                value = value.Substring(1);
            }

            if (value.Length == 0)
            {
                throw new ArgumentException("A variable name cannot be empty.", "triples");
            }

            input.Append('?').Append(value);
        }

        private static void AppendIri(
            StringBuilder input,
            string value,
            Prefix[] prefixes)
        {
            foreach (var prefix in prefixes)
            {
                var qualifiedPrefix = prefix.Name + ":";
                if (value.StartsWith(qualifiedPrefix, StringComparison.Ordinal)
                    && IsSimpleLocalName(
                        value.Substring(qualifiedPrefix.Length)))
                {
                    input.Append(value);
                    return;
                }
            }

            input.Append('<');
            AppendEscapedIri(input, value);
            input.Append('>');
        }

        private static bool IsSimpleLocalName(string value)
        {
            if (value.Length == 0)
            {
                return false;
            }

            foreach (var character in value)
            {
                if (!char.IsLetterOrDigit(character)
                    && character != '_'
                    && character != '-'
                    && character != '.')
                {
                    return false;
                }
            }

            return value[value.Length - 1] != '.';
        }

        private static string RequiredIdentifier(Term term, string description)
        {
            var value = RequiredTermText(term, description);
            if (value.StartsWith("_:", StringComparison.Ordinal))
            {
                value = value.Substring(2);
            }

            if (value.Length == 0)
            {
                throw new ArgumentException(
                    "A " + description + " cannot be empty.",
                    "triples");
            }

            return value;
        }

        private static string RequiredTermText(Term term, string description)
        {
            if (!term.Text.HasValue || term.Text.Value == null)
            {
                throw new ArgumentException(
                    "A " + description + " term must contain text.",
                    "triples");
            }

            return term.Text.Value;
        }

        private static void AppendEscapedLiteral(StringBuilder input, string value)
        {
            foreach (var character in value)
            {
                switch (character)
                {
                    case '\b':
                        input.Append("\\b");
                        break;
                    case '\t':
                        input.Append("\\t");
                        break;
                    case '\n':
                        input.Append("\\n");
                        break;
                    case '\f':
                        input.Append("\\f");
                        break;
                    case '\r':
                        input.Append("\\r");
                        break;
                    case '"':
                        input.Append("\\\"");
                        break;
                    case '\\':
                        input.Append("\\\\");
                        break;
                    default:
                        if (character < ' ')
                        {
                            AppendUnicodeEscape(input, character);
                        }
                        else
                        {
                            input.Append(character);
                        }

                        break;
                }
            }
        }

        private static void AppendEscapedIri(StringBuilder input, string value)
        {
            foreach (var character in value)
            {
                if (character <= ' '
                    || character == '<'
                    || character == '>'
                    || character == '"'
                    || character == '{'
                    || character == '}'
                    || character == '|'
                    || character == '^'
                    || character == '`'
                    || character == '\\')
                {
                    AppendUnicodeEscape(input, character);
                }
                else
                {
                    input.Append(character);
                }
            }
        }

        private static void AppendUnicodeEscape(
            StringBuilder input,
            char character)
        {
            input.Append("\\u")
                .Append(((int)character).ToString("X4"));
        }
    }

    internal sealed class PreparedReasonerSafeHandle
        : SafeHandleZeroOrMinusOneIsInvalid
    {
        internal PreparedReasonerSafeHandle(IntPtr handle)
            : base(true)
        {
            SetHandle(handle);
        }

        protected override unsafe bool ReleaseHandle()
        {
            Interop.NativeMethods.prepared_reasoner_free((void*)handle);
            return true;
        }
    }
}
