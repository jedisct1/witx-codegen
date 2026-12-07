use witx_codegen::{generate, Config, OutputType};

const WITX_SOURCES: &[&str] = &[
    "test_module.witx",
    "wasi_ephemeral_crypto_common.witx",
    "wasi_ephemeral_crypto_symmetric.witx",
    "wasi_experimental_http.witx",
];

const WITX_DIR: &str = env!("CARGO_MANIFEST_DIR");

#[test]
fn witx_parse() {
    for s in WITX_SOURCES {
        let p = format!("{}/tests/{}", WITX_DIR, s);

        println!("Parsing {}", p);

        let _witx = witx::load(p).unwrap();
    }
}

#[test]
fn generate_zig() {
    let mut c = Config {
        output_type: OutputType::Zig,
        output_file: Some("/dev/null".to_string()),
        ..Default::default()
    };

    for s in WITX_SOURCES {
        println!("Generate {}", s);

        let p = format!("{}/tests/{}", WITX_DIR, s);
        c.witx_files = vec![p];

        generate(&c).unwrap();
    }
}

#[test]
fn generate_doc() {
    let mut c = Config {
        output_type: OutputType::Doc,
        output_file: Some("/dev/null".to_string()),
        ..Default::default()
    };

    for s in WITX_SOURCES {
        println!("Generate {}", s);

        let p = format!("{}/tests/{}", WITX_DIR, s);
        c.witx_files = vec![p];

        generate(&c).unwrap();
    }
}

#[test]
fn generate_assemblyscript() {
    let mut c = Config {
        output_type: OutputType::AssemblyScript,
        output_file: Some("/dev/null".to_string()),
        ..Default::default()
    };

    for s in WITX_SOURCES {
        println!("Generate {}", s);

        let p = format!("{}/tests/{}", WITX_DIR, s);
        c.witx_files = vec![p];

        generate(&c).unwrap();
    }
}

#[test]
fn generate_cpp() {
    let mut c = Config {
        output_type: OutputType::Cpp,
        output_file: Some("/dev/null".to_string()),
        ..Default::default()
    };

    for s in WITX_SOURCES {
        println!("Generate {}", s);

        let p = format!("{}/tests/{}", WITX_DIR, s);
        c.witx_files = vec![p];

        generate(&c).unwrap();
    }
}

/// Tests run in parallel, so `name` has to be different for every call.
fn generate_bindings(output_type: OutputType, name: &str, witx_file: &str) -> String {
    let output_file = format!("{}/{}.out", env!("CARGO_TARGET_TMPDIR"), name);
    let c = Config {
        output_type,
        output_file: Some(output_file.clone()),
        witx_files: vec![format!("{}/tests/{}", WITX_DIR, witx_file)],
        ..Default::default()
    };
    generate(&c).unwrap();
    std::fs::read_to_string(output_file).unwrap()
}

#[test]
fn rust_bindings_compile() {
    // The generated code only checks type layouts when it is built for WebAssembly.
    let sysroot = std::process::Command::new("rustc")
        .args(["--print", "sysroot"])
        .output()
        .unwrap();
    let rustlib =
        std::path::Path::new(String::from_utf8(sysroot.stdout).unwrap().trim()).join("lib/rustlib");
    let mut targets = vec!["host"];
    match ["wasm32-wasip1", "wasm32-unknown-unknown", "wasm32-wasip2"]
        .iter()
        .find(|target| rustlib.join(target).join("lib").exists())
    {
        Some(wasm_target) => targets.push(wasm_target),
        None => eprintln!("no wasm32 target installed: type layouts are not checked"),
    }

    for s in WITX_SOURCES {
        let name = format!("rust_bindings_compile-{}", s);
        generate_bindings(OutputType::Rust, &name, s);
        for target in &targets {
            let mut rustc = std::process::Command::new("rustc");
            rustc
                .args([
                    "--edition",
                    "2021",
                    "--crate-type",
                    "lib",
                    "--emit=metadata",
                ])
                .args(["-A", "warnings", "--crate-name", "bindings"])
                .args(["--out-dir", env!("CARGO_TARGET_TMPDIR")]);
            if *target != "host" {
                rustc.args(["--target", target]);
            }
            let output = rustc
                .arg(format!("{}/{}.out", env!("CARGO_TARGET_TMPDIR"), name))
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{} doesn't compile for {}:\n{}",
                s,
                target,
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }
}

#[test]
fn rust_imports_keep_witx_names() {
    let bindings = generate_bindings(
        OutputType::Rust,
        "rust_imports_keep_witx_names",
        "wasi_ephemeral_crypto_symmetric.witx",
    );

    // Digits don't start a new word.
    assert!(bindings.contains("pub fn symmetric_state_options_get_u64("));
    assert!(!bindings.contains("u_64"));

    // `symmetric_key_id()` has a parameter named like the function.
    // The import is declared under another name, but is still the witx one.
    assert!(bindings.contains("#[link_name = \"symmetric_key_id\"]"));
    assert!(bindings.contains("fn symmetric_key_id_("));
}

#[test]
fn union_payload_follows_witx_layout() {
    // `opt_options` is a `u8` tag and a handle, so the payload comes after 3 bytes of padding.
    let witx = "wasi_ephemeral_crypto_common.witx";

    let rust = generate_bindings(OutputType::Rust, "union_layout_rust", witx);
    assert!(rust.contains("std::mem::offset_of!(OptOptions, member) == 4"));
    assert!(rust.contains("std::mem::size_of::<OptOptions>() == 8"));
    assert!(!rust.contains("packed"));

    let zig = generate_bindings(OutputType::Zig, "union_layout_zig", witx);
    assert!(zig.contains(
        "    __pad8_0: u8 = undefined,\n    __pad16_0: u16 = undefined,\n    member: extern union {"
    ));
    assert!(zig.contains("return OptOptions{ .tag = .none, .member = undefined };"));

    let cpp = generate_bindings(OutputType::Cpp, "union_layout_cpp", witx);
    assert!(cpp.contains(
        "struct __attribute__((packed, aligned(4))) OptOptions {\n    uint8_t tag;\n    uint8_t __pad8_0;\n    uint16_t __pad16_0;\n    OptOptionsMember member;\n};"
    ));
}
