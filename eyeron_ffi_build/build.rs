use eyeron_ffi::ffi_inventory;
use interoptopus_csharp::RustLibrary;
use interoptopus_csharp::dispatch::Dispatch;
use interoptopus_csharp::lang::meta::FileEmission;
use interoptopus_csharp::output::Target;

// By adding the interop generation logic into a `build.rs` that depends on
// our `eyeron_ffi` we ensure that upon `cargo build` both the `.dll`
// gets built, as well as the `.cs` files.
//
// Instead, if you used the unit test trick in the other examples, you will have
// to run both `cargo build` to produce the `.dll` and `cargo test`
// to produce the bindings (since `cargo test` does not imply `cargo build`).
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
        // You might also want to consider writing to `OUT_DIR` instead, since
        // writing to any other place from a `build.rs` is discouraged (we do
        // it here to simplify our example).
        .build()
        .process()?
        .write_buffers_to("bindings/")?;

    Ok(())
}