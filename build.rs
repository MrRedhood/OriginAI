use std::{env, path::PathBuf, process::Command};

fn run(command: &mut Command) {
    assert!(
        command.status().expect("CMake is required").success(),
        "{command:?}"
    );
}
fn main() {
    println!("cargo:rerun-if-changed=CMakeLists.txt");
    println!("cargo:rerun-if-changed=native");
    println!("cargo:rerun-if-env-changed=ANDROID_NDK_HOME");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("cpp");
    let mut config = Command::new("cmake");
    config
        .args(["-S", ".", "-B"])
        .arg(&out)
        .args(["-DBUILD_TESTING=OFF", "-DCMAKE_BUILD_TYPE=Release"]);
    if env::var("CARGO_CFG_TARGET_OS").unwrap() == "android" {
        let abi = match env::var("TARGET").unwrap().as_str() {
            "aarch64-linux-android" => "arm64-v8a",
            "armv7-linux-androideabi" => "armeabi-v7a",
            "x86_64-linux-android" => "x86_64",
            _ => panic!("unsupported Android target"),
        };
        let ndk = env::var("ANDROID_NDK_HOME").expect("set ANDROID_NDK_HOME");
        config
            .arg(format!(
                "-DCMAKE_TOOLCHAIN_FILE={ndk}/build/cmake/android.toolchain.cmake"
            ))
            .arg(format!("-DANDROID_ABI={abi}"))
            .args(["-DANDROID_PLATFORM=android-24", "-DANDROID_STL=none"]);
    }
    run(&mut config);
    run(Command::new("cmake").arg("--build").arg(&out));
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=decision");
    println!("cargo:rustc-link-lib=z");
}
