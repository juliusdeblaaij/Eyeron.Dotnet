use interoptopus::inventory::RustInventory;
use interoptopus::{function, builtins_string};
mod eyeron_ffi;

pub fn ffi_inventory() -> RustInventory {
    RustInventory::new()
        .register(builtins_string!())
        .register(function!(eyeron_ffi::reason))
        .validate()
}