# Releases

Download the archive for your platform and `SHA256SUMS.txt` from
[GitHub Releases](https://github.com/jussirantala/spx-option-synth/releases).
Linux and macOS archives are `.tar.gz`; Windows archives are `.zip`.

## Verify and unpack

In the download directory, verify the archive before unpacking it.

Linux:

```sh
sha256sum -c --ignore-missing SHA256SUMS.txt
```

macOS (replace the archive name with the one you downloaded):

```sh
archive=spx-option-synth-vX.Y.Z-aarch64-apple-darwin.tar.gz
shasum -a 256 "$archive"
grep " $archive$" SHA256SUMS.txt
```

The two printed SHA-256 values must match. Then unpack on Linux or macOS:

```sh
tar -xzf "$archive" # Set archive to your downloaded filename first.
cd "${archive%.tar.gz}"
./spx-option-synth --data-dir ./data
```

Windows (PowerShell; replace the archive name):

```powershell
$archive = 'spx-option-synth-vX.Y.Z-x86_64-pc-windows-msvc.zip'
Get-FileHash $archive -Algorithm SHA256
Select-String -Path SHA256SUMS.txt -SimpleMatch $archive
```

Compare the hash values (case does not matter). If they match:

```powershell
Expand-Archive $archive -DestinationPath .
Set-Location ($archive -replace '\.zip$', '')
.\spx-option-synth.exe --data-dir ./data
```

## Runtime configuration

Provide your data in `./data`. No rebuild is needed to configure a release.
From the unpacked directory, generate a starting configuration:

```sh
./spx-option-synth print-config > config.toml
./spx-option-synth --config config.toml --data-dir ./data
```

On Windows use `.\spx-option-synth.exe` instead. If the binary is on your
`PATH`, the equivalent commands are `spx-option-synth print-config > config.toml`
and `spx-option-synth --data-dir ./data`.

The environment variables `SPX_SYNTH_DATA_DIR`, `SPX_SYNTH_CONFIG`,
`SPX_SYNTH_BIND`, and `SPX_SYNTH_LOG` configure the data directory,
configuration file, listening address, and logging respectively. CLI flags
win over environment variables. The archive also includes `config.example.toml`,
the README and the `LICENSE` file (AGPL-3.0).

## Publishing (maintainers)

1. Bump the package version in `Cargo.toml` (and refresh `Cargo.lock` if needed).
   Submit a PR with a `chore(release): vX.Y.Z` commit.
2. After merging, check out the merged commit and publish its tag:

   ```sh
   git tag vX.Y.Z && git push origin vX.Y.Z
   ```

The workflow verifies that the tag without `v` matches the package version,
runs tests, builds required Linux (x86_64 and aarch64) and Windows (x86_64)
archives, and publishes them with `SHA256SUMS.txt`. macOS builds are best-effort
and do not block publication: both use an arm64 runner, with x86_64
cross-compiled. Available macOS archives are included in the release. Release notes are generated from the conventional-commit PR
titles. Tags containing `-`, such as `v0.2.0-rc.1`, become prereleases.
To retry a failed release, run the Release workflow manually with its existing
`tag` input. If a release was already published, reconcile that release before
retrying: creation does not overwrite an existing release.
