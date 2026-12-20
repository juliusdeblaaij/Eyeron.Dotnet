using Eyeron;

var document = EyeronReasoner.ParseN3("@prefix ex: <urn:test:>. bob:Alice ex:friend ex:Bob.");
Console.WriteLine($"errors={document.Errors.Length}");
foreach (var error in document.Errors)
{
    Console.WriteLine(error.Message);
}
