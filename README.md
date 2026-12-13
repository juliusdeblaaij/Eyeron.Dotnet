# Eyeron.Dotnet
Eyeron.Dotnet is a wrapper around the [Eyeron](https://github.com/eyereasoner/eyeron/tree/main) reasoner.
It offers native bindings and helpers to reduce back and forth marshalling and provide additional type information.

## Versioning and releases

Release versions are calculated by
[`paulhatch/semantic-version`](https://github.com/marketplace/actions/git-semantic-version) from
Conventional Commit messages and the latest `v<major>.<minor>.<patch>` Git tag. During CI, the
calculated version is applied to the Rust workspace with `cargo set-version --workspace`. MSBuild
then reads that same workspace version when it packs the NuGet package.

The initial release baseline is version `0.0.2`. Before the first run of the semantic-version
workflow, create and push a matching tag on the commit that produced that release:

```bash
git tag v0.0.2 <release-commit>
git push origin v0.0.2
```

After that baseline exists, normal and `feat:` commits imply patch releases while the project remains
on `0.x`. A breaking change marked with `!` or `BREAKING CHANGE:` implies a minor release under the
action's pre-v1 prerelease rules. Tag the calculated version, such as `v0.0.3` or `v0.1.0`, to
create that release.

## Building the NuGet package

The release workflow builds native libraries for Linux, Windows, and macOS on both x64 and ARM64,
then packs all six binaries into one NuGet package. Run the complete workflow on GitHub Actions so
each binary is compiled on a matching runner.

For a local host-only package, install the Rust toolchain and build with:

```bash
dotnet pack Eyeron.Dotnet/Eyeron.Dotnet.csproj \
    --configuration Release \
    --output artifacts
```

This local package contains only the current host runtime asset and is intended for testing, not
publishing.

NuGet.org publishing uses GitHub OIDC trusted publishing. Configure the `NUGET_USER` GitHub Actions
secret with the NuGet.org profile name, and add a matching trusted-publishing policy for this
repository on NuGet.org. A long-lived `NUGET_API_KEY` is only needed for a custom NuGet source.

`act` can validate the workflow structure, but it cannot reproduce the Windows, macOS, or ARM64
hosted-runner matrix:

```bash
act workflow_dispatch \
    --workflows .github/workflows/publish-nuget.yml \
    --env-file .act.env \
    --secret-file .act.secrets
```

### Local feed environment files

`.act.env`:

```dotenv
NUGET_SOURCE=http://localhost:5000/v3/index.json # Local Nuget feed, i.e. using Bagetter
NUGET_ALLOW_INSECURE_CONNECTIONS=true # Unless local Nueget feed uses HTTPS
```

`.act.secrets`:

```dotenv
NUGET_API_KEY=your-api-key
GITHUB_TOKEN=github_PAT
```
