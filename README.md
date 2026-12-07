# Eyeron.Dotnet
Eyeron.Dotnet is a wrapper around the [Eyeron](https://github.com/eyereasoner/eyeron/tree/main) reasoner.
It offers native bindings and helpers to reduce back and forth marshalling and provide additional type information.

## Updating the version

The Rust workspace version in `Cargo.toml` is the source of truth for both the Rust crates and the
NuGet package. Install [`cargo-edit`](https://github.com/killercup/cargo-edit) once, then update the
version with:

```bash
cargo set-version --workspace X.Y.Z
```

MSBuild reads the resulting workspace version when building or packing `Eyeron.Dotnet`.

## Building the NuGet package

Build the native Linux library and pack the package with:

```bash
cargo build --package eyeron_ffi --release
dotnet pack Eyeron.Dotnet/Eyeron.Dotnet.csproj -c Release
```

The publishing workflow runs the Cargo and .NET commands separately and uploads
`target/release/libeyeron_ffi.so` as the `eyeron-ffi-linux-x64` workflow artifact. MSBuild also
builds the `eyeron_ffi` Rust crate when needed and packs the resulting native library under
`runtimes/<runtime-identifier>/native/`. The package therefore contains the native asset for the
runtime of the machine that runs `dotnet pack`.

The publishing workflow verifies that the Linux package contains
`runtimes/linux-x64/native/libeyeron_ffi.so`. GitHub Actions publishes the NuGet package to
NuGet.org and requires the `NUGET_API_KEY` repository secret.
