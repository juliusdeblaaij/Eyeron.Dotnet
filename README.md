# Eyeron.Dotnet
Eyeron.Dotnet is a wrapper around the [Eyeron](https://github.com/eyereasoner/eyeron/tree/main) reasoner.
It offers native bindings and helpers to reduce back and forth marshalling and provide additional type information.

## Versioning and releases

Git tags are the source of truth for release versions. A release tag must use semantic versioning in
the form `<major>.<minor>.<patch>` and may have the optional prerelease suffix `-SNAPSHOT`. The
workflow also accepts a leading `v` for compatibility with existing tags. Major, minor, and patch
components must not contain leading zeroes.

When started manually, the workflow searches backward from the selected branch's current commit and
uses the nearest reachable semantic-version tag. Pushing a version tag uses that tag as the
selected release version. If no supported tag is reachable, the workflow fails before building or
publishing.

The version embedded in `Cargo.toml` is always the stable `major.minor.patch` value. The NuGet
package retains the optional `-SNAPSHOT` suffix. For example, tag `1.2.3-SNAPSHOT` produces Cargo
version `1.2.3` and NuGet package version `1.2.3-SNAPSHOT`.

Create and push the release tag on the commit to publish:

```bash
git tag 1.2.3-SNAPSHOT <release-commit>
git push origin 1.2.3-SNAPSHOT
```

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
