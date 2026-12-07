use interoptopus::ffi;
use interoptopus::{pattern::result::result_to_ffi};

/// Parse N3 and return the newly derived triples.
#[ffi(module = "eyeron")]
pub fn reason(input: ffi::CStrPtr) -> ffi::Result<ffi::String, ffi::String> {
    result_to_ffi(|| {
        let input = input
            .as_str()
            .map_err(|_| ffi::String::from("input is not valid UTF-8".to_string()))?;
        eyeron::reason(input)
            .map(ffi::String::from)
            .map_err(|err| ffi::String::from(err.to_string()))
    })
}
