use interoptopus::inventory::RustInventory;
use interoptopus::{builtins_string, builtins_vec, extra_type, ffi, function};
mod eyeron_ffi;

pub fn ffi_inventory() -> RustInventory {
    RustInventory::new()
        .register(builtins_string!())
        .register(builtins_vec!(ffi::String))
        .register(builtins_vec!(eyeron_ffi::Term))
        .register(builtins_vec!(eyeron_ffi::Prefix))
        .register(builtins_vec!(eyeron_ffi::Triple))
        .register(builtins_vec!(eyeron_ffi::FactSource))
        .register(builtins_vec!(eyeron_ffi::ProofVariableSource))
        .register(builtins_vec!(eyeron_ffi::Rule))
        .register(extra_type!(eyeron_ffi::Literal))
        .register(extra_type!(eyeron_ffi::Graph))
        .register(function!(eyeron_ffi::reason))
        .register(function!(eyeron_ffi::parse_n3))
        .validate()
}
