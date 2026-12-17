# Build the bindings and local NuGet package

Prerequisites for the portable Linux x64 build:

- Rust with the `x86_64-unknown-linux-gnu` target installed.
- Zig 0.17.1 on `PATH`, confirmed by `zig version`.
- `cargo-zigbuild`, installed with:

```sh
cargo install cargo-zigbuild --version 0.25.0 --locked
```

From the repository root:

```sh
cargo build --workspace
cargo zigbuild --release \
    --package eyeron_ffi \
    --target x86_64-unknown-linux-gnu.2.17
dotnet pack Eyeron.Dotnet/Eyeron.Dotnet.csproj \
    --configuration Release \
    --output artifacts
```

The initial workspace build runs the `eyeron_ffi_build` script, which uses
csbindgen to write `Eyeron.Dotnet/NativeMethods.g.cs` directly. Do not copy or
edit the generated file manually. The explicit release build creates the
`target/x86_64-unknown-linux-gnu/release/libeyeron_ffi.so` artifact consumed by
`dotnet pack`. The `.2.17` suffix sets the minimum glibc baseline so the binary
does not inherit a newer development-host glibc requirement.

The package includes the release native library at
`runtimes/linux-x64/native/libeyeron_ffi.so`. `dotnet build` and `dotnet pack`
also copy it to the same relative path under the build output directory.

Verify the portability and package contents explicitly:

```sh
readelf --version-info \
    target/x86_64-unknown-linux-gnu/release/libeyeron_ffi.so \
    | grep -o 'GLIBC_[0-9.]*' \
    | sort -Vu
unzip -l artifacts/Eyeron.0.0.1.nupkg \
    | grep 'runtimes/linux-x64/native/libeyeron_ffi.so'
```

The first command must not report a GLIBC version newer than 2.17. The second
must list the native library in the NuGet archive.
