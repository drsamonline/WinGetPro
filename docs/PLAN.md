# Plan — WinGetPro Suite

**Repository:** https://github.com/drsamonline/WinGetPro
**Written:** 2026-12-18

## Where it stands

A lean WinGet front-end for machines where Electron is not an option: pure-`std` Rust CLI,
Flask GUI, and a Force Install / Force Update / Force Uninstall trio that falls back to MSI
`{GUID}` recovery when `winget` will not cooperate. Seven passing Python tests and twelve Rust
tests make this the best-tested of the Flask-backed projects.

## Now — this fortnight

1. **Make the parser fail loudly.** Replace fixed column offsets with a header-driven parse,
   and assert the expected column count. If the layout is not recognised, return a typed error
   rather than guessed rows. Acceptance: a test with a synthetic older-format table fails cleanly.
2. **Check the `winget` version at startup** and warn when it is below the version the parser was
   written against. Acceptance: the version appears in `--json` status output.
3. **Pin the Force Uninstall path with tests.** Registry writes are the highest-consequence code
   here; add a test double for the registry and cover the `{GUID}` recovery branch.

## Next — one to three months

4. **A dry-run mode** that shows exactly which command would run, before it runs.
5. **Batch job history**, so a failed 30-app install can be resumed from where it stopped.
6. **Shared download/verify helper.** The pattern of "fetch a binary, verify, unpack beside the
   exe" already exists in `MyChrome`; reuse it rather than growing a second one.

## Later — once the above is green

7. Export/import an app set as a portable manifest, so a new machine can be brought to parity.
8. A headless mode for provisioning scripts.

## What to reuse from your own fleet

- **`MyChrome`** — downloads, unpacks beside the executable, runs with its own profile, no
  installer. The model for any "fetch and run" behaviour here.
- **`All4ONE`** — 403 tools in one portable binary; check whether an app-inventory command already
  exists there before writing one.
- **`TOOLWORKS`** — 969 tools in a searchable index; a good place to register this suite.
- **`trestle`** / **`savehorse`** — the Rust-workspace pattern, if this ever grows past one binary.
- **`backup`** — snapshot before touching the registry-writing paths.


## Non-goals

- No Microsoft Store integration, no licence-key management.
- No Electron, no Node runtime.
- Never write to the registry outside the MSI uninstall path.

## Definition of done per milestone

A milestone ships when the parser has a failure test for an unrecognised layout, `pytest` and
`cargo test` are green on Windows, and the release zip verifies against `SHA256SUMS.txt`.
