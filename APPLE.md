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
├── ios/App/
│   └── project.yml        # or the generated App.xcodeproj
├── xcodegen/
│   └── wrapper/main.m
├── Dioxus.toml
└── src/
```

## One-time setup on a Mac

```bash
brew install xcodegen
# The app-specific project.yml is already mirrored to ios/App/project.yml.
# Only set DEVELOPMENT_TEAM in ios/App/project.yml.
xcodegen generate --spec ios/App/project.yml
git add ios/App/App.xcodeproj ios/App/project.yml
git commit -m "build(apple): add Xcode Cloud wrapper"
git push
```

In App Store Connect → Xcode Cloud:

1. Create (or keep) the workflow for the repository.
2. Choose `ios/App/App.xcodeproj` and the scheme `App` (iOS) or
   `App-macOS` (macOS). Existing Capacitor workflows that already point at
   `ios/App/App.xcodeproj` with scheme `App` continue to work after the project
   is generated and committed.
3. Keep the default archive action; Xcode Cloud runs the `ci_scripts` hooks.
4. Set the distribution method (App Store / TestFlight / Developer ID).

## What the mirror preserves

`mirror-rust-app.sh` regenerates the app, `scripts/`, `ci_scripts/`,
`xcodegen/` and `ios/App/project.yml`, but keeps `ios/App/App.xcodeproj`.
Commit the generated project once from the Mac; later mirror runs do not delete
it. The first mirror after the migration removes the old Capacitor `ios/` tree
once, before the wrapper spec exists.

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
