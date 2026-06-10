use std::env;
use std::path::PathBuf;

use bindgen::callbacks::ParseCallbacks;

fn main() {
    println!("cargo:rerun-if-env-changed=NEMAGFX_LIB_DIR");
    let lib_dir = env::var("NEMAGFX_LIB_DIR").unwrap_or_else(|_| "lib".to_string());
    println!("cargo:rustc-link-search={lib_dir}");

    let target = env::var("TARGET").unwrap();
    let hard_float = target.ends_with("eabihf");
    let wc16 = cfg!(feature = "wc16");
    let lib_name = match (hard_float, wc16) {
        (true,  true)  => "nemagfx-float-abi-hard-wc16",
        (true,  false) => "nemagfx-float-abi-hard",
        (false, true)  => "nemagfx-wc16",
        (false, false) => "nemagfx",
    };
    println!("cargo:rustc-link-lib={lib_name}");
    let bindings = bindgen::Builder::default()
        .header("wrapper.h")
        .clang_arg("-Istdlib")
        .use_core()
        .ctypes_prefix("::core::ffi")
        .wrap_static_fns(true)
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .parse_callbacks(Box::new(ProcessComments))
        .generate()
        .expect("Unable to generate bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");
}

#[derive(Debug)]
struct ProcessComments;

impl ParseCallbacks for ProcessComments {
    fn process_comment(&self, comment: &str) -> Option<String> {
        match doxygen_bindgen::transform(comment) {
            Ok(res) => Some(res),
            Err(err) => {
                println!("cargo:warning=Problem processing doxygen comment: {comment}\n{err}");
                None
            }
        }
    }
}
