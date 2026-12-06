# Apple builds (Xcode Cloud)

macOS and iOS are built in **Xcode Cloud**, not in GitHub Actions. The
repository contains the hooks Xcode Cloud runs plus a minimal Xcode wrapper that
turns the Rust/Dioxus bundle into a normal Xcode app archive.

## Per-app repository

Xcode Cloud is configured per repository, so use the mirrored app repos
(`ignite-mobile`, `ignite-admin-mobile`, `elizon-discoverer`). The mirror script
copies this directory:

```
<app repo>/
├── ci_scripts/
│   ├── ci_post_clone.sh
│   ├── ci_pre_xcodebuild.sh
│   ├── ci_post_xcodebuild.sh
│   └── build-in-xcode.sh
├── xcodegen/
│   ├── project.yml
│   └── wrapper/main.m
├── Dioxus.toml
└── src/
```

## One-time setup on a Mac

```bash
brew install xcodegen
cp -R xcodegen/. .
# Edit project.yml:
#   - PRODUCT_NAME (the crate/binary name, e.g. ignite-mobile)
#   - PRODUCT_BUNDLE_IDENTIFIER (must equal bundle.identifier in Dioxus.toml)
#   - DEVELOPMENT_TEAM
xcodegen generate --spec project.yml
git add Ignite.xcodeproj project.yml wrapper ci_scripts
git commit -m "build(apple): add Xcode Cloud wrapper"
```

In App Store Connect → Xcode Cloud:

1. Create a workflow for the repository.
2. Choose `Ignite.xcodeproj` and the scheme `Ignite-macOS` or `Ignite-iOS`.
3. Keep the default archive action; Xcode Cloud runs the `ci_scripts` hooks.
4. Set the distribution method (App Store / TestFlight / Developer ID).

## What the mirror preserves

`mirror-rust-app.sh` regenerates the app, `scripts/`, `ci_scripts/` and
`xcodegen/`, but keeps the generated `*.xcodeproj`, the root `project.yml` and
the root `wrapper/` directory. Commit those once from the Mac; later mirror runs
do not delete them.

## What the hooks do

- `ci_post_clone.sh` installs Rust `1.100.0`, the Apple targets and the Dioxus
  CLI `0.7.10`.
- `build-in-xcode.sh` runs `dx bundle` (`--desktop --package-types macos` or
  `--ios --package-types ios`), checks that the produced `CFBundleIdentifier`
  matches the Xcode target, and copies the `.app` into `$BUILT_PRODUCTS_DIR`.
  Xcode signs and archives the result.
- `ci_post_xcodebuild.sh` creates a DMG for macOS in
  `$CI_DERIVED_DATA_PATH/artifacts/`; iOS archives are the distributable
  artifact.

## Constraints

- The wrapper's `PRODUCT_BUNDLE_IDENTIFIER` and the `Dioxus.toml`
  `bundle.identifier` must match, otherwise the hook fails early.
- The app is network-only; no special entitlements beyond the defaults are
  needed. If a brand adds capabilities (e.g. keychain, associated domains), set
  them in the Xcode target; the Dioxus `[ios.entitlements]` section covers the
  generated bundle in non-Xcode builds.
- The DMG step exists for direct distribution. App Store/TestFlight builds use
  the archive; no DMG is uploaded.
- Do not run `dx bundle --ios` in GitHub Actions; Xcode Cloud owns signing and
  provisioning.
