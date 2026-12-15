// evl-sys build script, patched for packaged builds.
//
// Differs from upstream only in where generated files land: everything
// goes to OUT_DIR, because the crate source lives in the read-only
// system Cargo registry when downstream packages build it.

use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rustc-link-lib=evl");
    println!("cargo:rerun-if-changed=wrapper.h");

    let mut builder = bindgen::builder();
    for arg in clang_args() {
        builder = builder.clang_arg(arg);
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let static_fns_c = out_dir.join("static_fns_wrappers.c");

    let bindings = builder
        .size_t_is_usize(true)
        .derive_default(true)
        .allowlist_function("evl_.*")
        .allowlist_type("evl_.*")
        .allowlist_var("evl_.*")
        .allowlist_function("oob_.*")
        .blocklist_function("evl_sigdebug_handler")
        .blocklist_type("siginfo_.*")
        .clang_args([format!("-I{}", manifest_dir.join("vendor").display()), "-D_GNU_SOURCE".into()])
        .header(manifest_dir.join("wrapper.h").to_str().unwrap())
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .wrap_static_fns(true)
        .wrap_static_fns_path(out_dir.join("static_fns_wrappers"))
        .generate()
        .expect("Unable to generate bindings");

    if static_fns_c.exists() {
        cc::Build::new()
            .file(&static_fns_c)
            .include(manifest_dir.join("vendor"))
            .compile("static_fns_wrappers");
        println!("cargo:rustc-link-lib=static_fns_wrappers");
    }

    bindings
        .write_to_file(out_dir.join("bindings.rs"))
        .expect("Couldn't write bindings!");
}

pub fn clang_args() -> Vec<String> {
    let Ok(compiler) = cc::Build::new().try_get_compiler() else {
        return Vec::new();
    };
    let mut args = Vec::new();
    if let Some(sysroot) = target_sysroot(&compiler) {
        args.push(format!("--sysroot={}", sysroot.display()));
    }
    args.extend(macro_args(&compiler));
    args
}

pub fn target_sysroot(compiler: &cc::Tool) -> Option<PathBuf> {
    let out = compiler
        .to_command()
        .arg("-print-sysroot")
        .output()
        .ok()?;
    let dir = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (out.status.success() && !dir.is_empty() && dir != "/").then(|| PathBuf::from(dir))
}

pub fn macro_args(compiler: &cc::Tool) -> Vec<String> {
    let mut args = Vec::new();
    let command = compiler.to_command();
    let mut flags = command.get_args().map(|a| a.to_string_lossy().into_owned());
    while let Some(flag) = flags.next() {
        if flag == "-D" || flag == "-U" {
            if let Some(value) = flags.next() {
                args.push(format!("{flag}{value}"));
            }
        } else if flag.starts_with("-D") || flag.starts_with("-U") {
            args.push(flag);
        }
    }
    args
}
