#!/usr/bin/env python3
"""Generate the iOS and macOS Xcode wrapper projects for the three apps.

Requires the `pbxproj` Python package:

    uv venv /tmp/xcodeenv && source /tmp/xcodeenv/bin/activate
    uv pip install pbxproj
    python mobile/scripts/generate-xcode-projects.py

Uses template.pbxproj as a structural template, strips every old file, and
leaves one Objective-C placeholder plus the ci_scripts build phase.
"""
import os
import shutil
from pathlib import Path

from pbxproj import XcodeProject
from pbxproj.pbxsections import PBXFileReference, PBXBuildFile, PBXShellScriptBuildPhase

ROOT = Path(__file__).resolve().parents[2]
TEMPLATE = ROOT / "mobile/packaging/apple/xcodegen/template.pbxproj"
SCHEME_TEMPLATE = ROOT / "mobile/packaging/apple/xcodegen/App.xcscheme"

IDS = {
    "project": "504EC2FC1FED79650016851F",
    "main": "504EC2FB1FED79650016851F",
    "products": "504EC3051FED79650016851F",
    "app_group": "504EC3061FED79650016851F",
    "target": "504EC3031FED79650016851F",
    "sources": "504EC3001FED79650016851F",
    "frameworks": "504EC3011FED79650016851F",
    "resources": "504EC3021FED79650016851F",
    "product_ref": "504EC3041FED79650016851F",
    "target_configs": "504EC3161FED79650016851F",
    "project_configs": "504EC2FF1FED79650016851F",
    "p_debug": "504EC3141FED79650016851F",
    "p_release": "504EC3151FED79650016851F",
    "t_debug": "504EC3171FED79650016851F",
    "t_release": "504EC3181FED79650016851F",
}

APPS = {
    "ignite-mobile": ("com.ignitepanel.mobile", "Ignite", "ignite-mobile"),
    "ignite-admin-mobile": ("com.ignitepanel.admin", "Ignite Admin", "ignite-admin-mobile"),
    "elizon-discoverer": ("com.ignitepanel.discoverer", "elizon", "elizon-discoverer"),
}


def drop(obj, key):
    if key in obj:
        del obj[key]


def build(platform, bundle_id, display_name, product, out_dir, scheme_name):
    p = XcodeProject.load(str(TEMPLATE))
    o = p.objects
    keep = set(IDS.values())
    for key in list(o.get_keys()):
        if key not in keep:
            del o[key]

    script = PBXShellScriptBuildPhase.create(
        f'"$SRCROOT/../../ci_scripts/build-in-xcode.sh" {platform}\n',
        name="Build Rust app",
    )
    script["alwaysOutOfDate"] = 1
    main_ref = PBXFileReference.create("../../xcodegen/wrapper/main.m", "<group>")
    main_ref.set_last_known_file_type("sourcecode.c.objc")
    main_build = PBXBuildFile.create(main_ref)
    for obj in (main_ref, main_build, script):
        o[obj.get_id()] = obj

    app_group = o[IDS["app_group"]]
    app_group.children = [main_ref.get_id()]
    app_group.path = "."
    app_group.name = "App"
    o[IDS["main"]].children = [IDS["app_group"], IDS["products"]]
    o[IDS["products"]].children = [IDS["product_ref"]]

    o[IDS["sources"]].files = [main_build.get_id()]
    o[IDS["frameworks"]].files = []
    o[IDS["resources"]].files = []

    target = o[IDS["target"]]
    target.name = "App-macOS" if platform == "macos" else "App"
    target.productName = target.name
    target.buildPhases = [
        IDS["sources"],
        IDS["frameworks"],
        IDS["resources"],
        script.get_id(),
    ]
    drop(target, "packageProductDependencies")
    drop(target, "packageProductDependencies")

    product_ref = o[IDS["product_ref"]]
    product_ref.path = f"{product}.app"
    product_ref.name = f"{product}.app"

    for cid in (IDS["p_debug"], IDS["p_release"]):
        drop(o[cid], "baseConfigurationReference")
        drop(o[cid].buildSettings, "CODE_SIGN_IDENTITY")
        drop(o[cid].buildSettings, "DEVELOPMENT_TEAM")
        if platform == "ios":
            o[cid].buildSettings.SDKROOT = "iphoneos"
            o[cid].buildSettings.IPHONEOS_DEPLOYMENT_TARGET = "15.0"
            drop(o[cid].buildSettings, "MACOSX_DEPLOYMENT_TARGET")
        else:
            o[cid].buildSettings.SDKROOT = "macosx"
            o[cid].buildSettings.MACOSX_DEPLOYMENT_TARGET = "11.0"
            drop(o[cid].buildSettings, "IPHONEOS_DEPLOYMENT_TARGET")

    for cid in (IDS["t_debug"], IDS["t_release"]):
        bs = o[cid].buildSettings
        for key in (
            "ASSETCATALOG_COMPILER_APPICON_NAME",
            "CODE_SIGN_ENTITLEMENTS",
            "DEVELOPMENT_TEAM",
            "INFOPLIST_FILE",
            "INFOPLIST_KEY_LSApplicationCategoryType",
            "IPHONEOS_DEPLOYMENT_TARGET",
            "MACOSX_DEPLOYMENT_TARGET",
            "OTHER_SWIFT_FLAGS",
            "PROVISIONING_PROFILE_SPECIFIER",
            "SUPPORTED_PLATFORMS",
            "SUPPORTS_MACCATALYST",
            "SUPPORTS_MAC_DESIGNED_FOR_IPHONE_IPAD",
            "SUPPORTS_XR_DESIGNED_FOR_IPHONE_IPAD",
            "TARGETED_DEVICE_FAMILY",
        ):
            drop(bs, key)
        bs.PRODUCT_BUNDLE_IDENTIFIER = bundle_id
        bs.PRODUCT_NAME = product
        bs.GENERATE_INFOPLIST_FILE = "YES"
        bs.INFOPLIST_KEY_CFBundleDisplayName = display_name
        bs.MARKETING_VERSION = "1.0.0"
        bs.CURRENT_PROJECT_VERSION = "1"
        bs.CODE_SIGN_STYLE = "Automatic"
        # Team of the existing Capacitor app; override in App Store Connect if
        # a brand uses a different Apple team.
        bs.DEVELOPMENT_TEAM = "6Y6CKYUVM6"
        bs.SWIFT_VERSION = "5.0"
        if platform == "ios":
            bs.SDKROOT = "iphoneos"
            bs.IPHONEOS_DEPLOYMENT_TARGET = "15.0"
            bs.SUPPORTED_PLATFORMS = "iphoneos iphonesimulator"
            bs.TARGETED_DEVICE_FAMILY = "1,2"
            bs.INFOPLIST_KEY_UILaunchScreen_Generation = "YES"
        else:
            bs.SDKROOT = "macosx"
            bs.MACOSX_DEPLOYMENT_TARGET = "11.0"
            bs.SUPPORTED_PLATFORMS = "macosx"
            bs.ENABLE_HARDENED_RUNTIME = "YES"
            bs.CODE_SIGN_ENTITLEMENTS = "../../xcodegen/wrapper/Ignite.entitlements"

    project = o[IDS["project"]]
    drop(project, "packageReferences")
    project.targets = [IDS["target"]]

    out_dir.mkdir(parents=True, exist_ok=True)
    p.save(str(out_dir / "project.pbxproj"))

    # Shared scheme
    schemes = out_dir / "xcshareddata" / "xcschemes"
    schemes.mkdir(parents=True, exist_ok=True)
    scheme = SCHEME_TEMPLATE.read_text()
    scheme = scheme.replace('BlueprintIdentifier = "504EC3031FED79650016851F"', f'BlueprintIdentifier = "{IDS["target"]}"')
    scheme = scheme.replace('BuildableName = "elizon.app"', f'BuildableName = "{product}.app"')
    scheme = scheme.replace('BlueprintName = "App"', f'BlueprintName = "{target.name}"')
    scheme = scheme.replace('ReferencedContainer = "container:App.xcodeproj"',
                            f'ReferencedContainer = "container:{out_dir.name}"')
    (schemes / f"{scheme_name}.xcscheme").write_text(scheme)

    workspace = out_dir / "project.xcworkspace"
    workspace.mkdir(parents=True, exist_ok=True)
    (workspace / "contents.xcworkspacedata").write_text(
        '<?xml version="1.0" encoding="UTF-8"?>\n'
        '<Workspace version="1.0">\n'
        '   <FileRef location="self:">\n'
        '   </FileRef>\n'
        '</Workspace>\n'
    )

    # Parse the result so a broken file fails here, not in Xcode Cloud.
    XcodeProject.load(str(out_dir / "project.pbxproj"))
    print("generated", out_dir)


for app, (bundle_id, display, product) in APPS.items():
    base = ROOT / "mobile" / app
    build("ios", bundle_id, display, product, base / "ios/App/App.xcodeproj", "App")
    build("macos", bundle_id, display, product, base / "macos/App/App-macOS.xcodeproj", "App-macOS")
