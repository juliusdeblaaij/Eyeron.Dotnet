fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=../eyeron_ffi/src/eyeron_ffi.rs");

    csbindgen::Builder::default()
        .input_extern_file("../eyeron_ffi/src/eyeron_ffi.rs")
        .csharp_dll_name("eyeron_ffi")
        .csharp_namespace("Eyeron.Interop")
        .csharp_class_name("NativeMethods")
        .csharp_class_accessibility("internal")
        .csharp_use_nint_types(false)
        .always_included_types([
            "Prefix",
            "PrefixSlice",
            "SourceRef",
            "ProofVariableSource",
            "ProofVariableSourceSlice",
            "Literal",
            "TermKind",
            "Term",
            "TermSlice",
            "StringSlice",
            "Triple",
            "TripleSlice",
            "FactSource",
            "FactSourceSlice",
            "Graph",
            "Rule",
            "RuleSlice",
        ])
        .generate_csharp_file("../Eyeron.Dotnet/NativeMethods.g.cs")?;

    Ok(())
}
