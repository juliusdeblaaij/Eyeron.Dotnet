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

```bash
act workflow_dispatch \
    --workflows .github/workflows/publish-nuget.yml \
    --container-daemon-socket "unix://$XDG_RUNTIME_DIR/podman/podman.sock" \
    --env-file .act.env \
    --secret-file .act.secrets \
    --artifact-server-path /tmp/act-artifacts
```

### ENV files
.act.env
NUGET_SOURCE=http://localhost:5000/v3/index.json # Local Nuget feed, i.e. using Bagetter
NUGET_ALLOW_INSECURE_CONNECTIONS=true # Unless local Nueget feed uses HTTPS

.act.secrets
NUGET_API_KEY=your-api-key
GITHUB_TOKEN=github_PAT