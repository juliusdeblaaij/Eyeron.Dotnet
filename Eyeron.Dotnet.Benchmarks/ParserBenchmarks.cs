using BenchmarkDotNet.Attributes;

namespace Eyeron.Dotnet.Benchmarks;

[MemoryDiagnoser]
public class ParserBenchmarks
{
    // Replace this value with the N3 input that should be benchmarked.
    private const string N3 =
        """
        @prefix : <https://example.org/n3-deep-embed/> .
        @prefix ex: <https://example.org/ns#> .
        @prefix rdf: <http://www.w3.org/1999/02/22-rdf-syntax-ns#> .
        @prefix xsd: <http://www.w3.org/2001/XMLSchema#> .


        @forAll :s, :p, :o, :ctx1, :ctx2, :ctx3 .
        @forSome :b1, :b2, :b3 .

        # Level 1 -> Level 2 -> Level 3 -> Level 4 formula nesting with mixed Terms
        ex:rootClaim ex:asserts {
        :ctx1 ex:believes {
            :ctx2 ex:reports {
            :ctx3 ex:contains {
                :b1 ex:hasTitle "Nested Leaf Claim"@en ;
                    ex:confidence "0.95"^^xsd:decimal ;
                    ex:evidenceList (
                    ex:doc1
                    [ ex:refId "REF-42" ; ex:verified true ]
                    ( "inner-1" "inner-2" )
                    ) .
            } .
            } .
        } .
        } .

        # Deeply nested formulas used as subjects, predicates-via-vars, and objects in rules
        {
        {
            {
            :s :p :o .
            _:localBlank ex:tag "level-3-in-antecedent" .
            } ex:subFormula ex:marker .
        } ex:midFormula ( :s :p :o ) .
        } => {
        {
            :b2 ex:derivedFrom :s ;
                ex:payload {
                :b3 ex:deepConclusion "reached-depth-4" ;
                    ex:listOfFormulas (
                        { ex:a ex:b "leaf-a" }
                        { ex:c ex:d "leaf-b"^^xsd:string }
                    ) .
                } .
        } ex:consequentWrapper true .
        } .
        """;

    [GlobalSetup]
    public void VerifyInput()
    {
        _ = Parse();
    }

    [Benchmark]
    public int Parse()
    {
        using var result = Eyeron.Interop.parse_n3(N3);
        if (!result.IsOk)
        {
            throw new InvalidOperationException($"The parser rejected N3: {result}");
        }

        return Count(result.AsOk());
    }

    private static int Count(Document document)
    {
        var count = 0;

        for (var i = 0; i < document.facts.Count; i++)
        {
            var triple = document.facts[i];
            count += Count(triple.subject);
            count += Count(triple.predicate);
            count += Count(triple.object_term);
        }

        for (var i = 0; i < document.rules.Count; i++)
        {
            var rule = document.rules[i];
            count += Count(rule.premise);
            count += Count(rule.conclusion);
        }

        return count;
    }

    private static int Count(Graph graph)
    {
        var count = 0;

        for (var i = 0; i < graph.triples.Count; i++)
        {
            var triple = graph.triples[i];
            count += Count(triple.subject);
            count += Count(triple.predicate);
            count += Count(triple.object_term);
        }

        return count;
    }

    private static int Count(Term term)
    {
        var count = 1;

        if (term.IsList)
        {
            var children = term.AsList();
            for (var i = 0; i < children.Count; i++)
            {
                count += Count(children[i]);
            }
        }
        else if (term.IsFormula)
        {
            count += Count(term.AsFormula());
        }

        return count;
    }

}
