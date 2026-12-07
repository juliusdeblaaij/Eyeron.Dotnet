use eyeron_ffi::ffi_inventory;
use interoptopus_csharp::RustLibrary;
use interoptopus_csharp::dispatch::Dispatch;
use interoptopus_csharp::lang::meta::FileEmission;
use interoptopus_csharp::output::Target;

fn main() -> Result<(), Box<dyn std::error::Error>> {

    let dispatch = Dispatch::custom(|item, _| match item.emission {
        FileEmission::Common => Target::new("Interop.Common.cs", "Eyeron.Common"),
        FileEmission::Default | FileEmission::CustomModule(_) => {
            Target::new("Interop.cs", "Eyeron")
        }
    });

    RustLibrary::builder(ffi_inventory())
        .dll_name("eyeron_ffi")
        .dispatch(dispatch)
        .build()
        .process()?
        .write_buffers_to("../Eyeron.Dotnet")?;
    Ok(())
}