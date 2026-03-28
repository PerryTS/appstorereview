use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    let out_dir = env::var("OUT_DIR").unwrap();
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let swift_dir = Path::new(&manifest_dir).join("swift");
    let swift_source = swift_dir.join("review_bridge.swift");

    println!("cargo:rerun-if-changed={}", swift_source.display());

    let target = env::var("TARGET").unwrap_or_default();
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();

    let (swift_target, sdk_name) = match target.as_str() {
        t if t.contains("aarch64-apple-ios") && !t.contains("sim") && !t.contains("macabi") => {
            ("arm64-apple-ios16.0".to_string(), "iphoneos".to_string())
        }
        t if t.contains("aarch64-apple-ios-sim") => {
            ("arm64-apple-ios16.0-simulator".to_string(), "iphonesimulator".to_string())
        }
        t if t.contains("x86_64-apple-ios") => {
            ("x86_64-apple-ios16.0-simulator".to_string(), "iphonesimulator".to_string())
        }
        t if t.contains("aarch64-apple-darwin") => {
            ("arm64-apple-macosx13.0".to_string(), "macosx".to_string())
        }
        t if t.contains("x86_64-apple-darwin") => {
            ("x86_64-apple-macosx13.0".to_string(), "macosx".to_string())
        }
        _ => {
            ("arm64-apple-macosx13.0".to_string(), "macosx".to_string())
        }
    };

    let sdk_path_output = Command::new("xcrun")
        .args(["--sdk", &sdk_name, "--show-sdk-path"])
        .output()
        .expect("Failed to run xcrun to find SDK path");
    let sdk_path = String::from_utf8(sdk_path_output.stdout)
        .unwrap()
        .trim()
        .to_string();

    let swift_lib_output = Command::new("xcrun")
        .args(["--sdk", &sdk_name, "--find", "swiftc"])
        .output()
        .expect("Failed to find swiftc");
    let swiftc_path = String::from_utf8(swift_lib_output.stdout)
        .unwrap()
        .trim()
        .to_string();

    let output_lib = PathBuf::from(&out_dir).join("libreview_bridge.a");

    let status = Command::new(&swiftc_path)
        .args([
            "-emit-library",
            "-static",
            "-module-name",
            "ReviewBridge",
            "-target",
            &swift_target,
            "-sdk",
            &sdk_path,
            "-framework",
            "StoreKit",
            "-o",
            output_lib.to_str().unwrap(),
            swift_source.to_str().unwrap(),
        ])
        .status()
        .expect("Failed to compile Swift source");

    if !status.success() {
        panic!("swiftc failed to compile review_bridge.swift");
    }

    println!("cargo:rustc-link-search=native={}", out_dir);
    println!("cargo:rustc-link-lib=static=review_bridge");

    let swift_lib_dir = if target_os == "ios" {
        format!("{}/usr/lib/swift", sdk_path)
    } else {
        let toolchain_output = Command::new("xcrun")
            .args(["--toolchain", "default", "--find", "swift"])
            .output()
            .ok();

        if let Some(output) = toolchain_output {
            let swift_path = String::from_utf8(output.stdout).unwrap().trim().to_string();
            let toolchain_dir = Path::new(&swift_path)
                .parent()
                .and_then(|p| p.parent())
                .unwrap_or(Path::new("/usr"));
            format!("{}/lib/swift/{}", toolchain_dir.display(), sdk_name)
        } else {
            format!("/usr/lib/swift/{}", sdk_name)
        }
    };

    if Path::new(&swift_lib_dir).exists() {
        println!("cargo:rustc-link-search=native={}", swift_lib_dir);
    }

    let sdk_swift_lib = format!("{}/usr/lib/swift", sdk_path);
    if Path::new(&sdk_swift_lib).exists() {
        println!("cargo:rustc-link-search=native={}", sdk_swift_lib);
    }
}
