//! `pm-machine-ios`'s committed C header, which `main.m` includes for both apps, and this crate's
//! `src/ffi.rs` describe the same functions, as `pm-machine-ios`'s own test checks its own.
//!
//! C has no name mangling, so a Rust function whose parameters changed still links against a stale
//! declaration, and the call goes wrong on a device. Both files are read as text, since
//! `src/ffi.rs` is compiled only for iOS.

/// Each function as (name, C return type, C parameter list).
const SURFACE: &[(&str, &str, &str)] = &[
    (
        "pm_machine_configure",
        "void",
        "const char *support, const char *documents",
    ),
    (
        "pm_machine_set_bluetooth_pairing",
        "void",
        "void (*show)(void)",
    ),
    (
        "pm_machine_set_package_picker",
        "void",
        "void (*show)(void)",
    ),
    ("pm_machine_open_package", "void", "const char *path"),
    ("SDL_main", "int", "int argc, char *argv[]"),
];

const HEADER: &str = include_str!("../../pm-machine-ios/include/pm_machine.h");
const FFI: &str = include_str!("../src/ffi.rs");

/// Every declared function is exported, and every exported function is declared.
#[test]
fn the_header_and_the_rust_agree_about_which_functions_exist() {
    for (name, ret, params) in SURFACE {
        let declaration = format!("{ret} {name}({params});");
        assert!(
            HEADER.contains(&declaration),
            "pm-machine-ios/include/pm_machine.h does not declare `{declaration}`",
        );
        assert!(
            FFI.contains(&format!("fn {name}(")),
            "src/ffi.rs does not export `{name}`",
        );
    }
    let exported = FFI.matches("pub extern \"C\" fn ").count()
        + FFI.matches("pub unsafe extern \"C\" fn ").count();
    assert_eq!(
        exported,
        SURFACE.len(),
        "src/ffi.rs exports {exported} functions; this test knows about {}",
        SURFACE.len(),
    );
}

/// Each export is `no_mangle` and catches its own panics.
#[test]
fn every_export_is_no_mangle_and_catches_its_own_panics() {
    assert_eq!(FFI.matches("#[unsafe(no_mangle)]").count(), SURFACE.len());
    assert!(FFI.matches("guard(").count() >= SURFACE.len());
}

/// The header says the caller creates the two folders, since this library creates neither.
#[test]
fn the_header_says_who_creates_the_folders() {
    assert!(HEADER.contains("this library creates neither"));
}
