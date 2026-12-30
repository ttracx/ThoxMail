// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Windows only: embed the app icon and version info (VERSIONINFO) into `thoxmail.exe`, so it
//! shows in Explorer, the taskbar, the Start menu and Alt-Tab. And see that libraries come from
//! System32 alone, never from the program's own folder: a linker flag for what it imports, and
//! the manifest (`packaging/windows/thoxmail.manifest`) for what is loaded while it runs.
//!
//! On every other target this does nothing. A missing resource compiler is a warning, so a
//! cross-compile from macOS or Linux still links, unless `THOXMAIL_REQUIRE_WINRES=1` turns it
//! into an error (for release builds).

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../assets/app-icon/thoxmail.ico");
    println!("cargo:rerun-if-changed=../../packaging/windows/thoxmail.manifest");
    println!("cargo:rerun-if-env-changed=THOXMAIL_REQUIRE_WINRES");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        // LOAD_LIBRARY_SEARCH_SYSTEM32
        println!("cargo:rustc-link-arg-bins=/DEPENDENTLOADFLAG:0x800");
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("../../assets/app-icon/thoxmail.ico")
        .set_manifest_file("../../packaging/windows/thoxmail.manifest")
        .set("ProductName", "ThoxMail")
        .set("FileDescription", "ThoxMail mail and calendar")
        .set("CompanyName", "THOX.ai LLC")
        .set("LegalCopyright", "Copyright (c) 2026 THOX.ai LLC and the MailCraft contributors. MIT OR Apache-2.0.")
        .set("OriginalFilename", "thoxmail.exe")
        .set("InternalName", "thoxmail");
    if let Err(e) = res.compile() {
        if std::env::var_os("THOXMAIL_REQUIRE_WINRES").is_some() {
            eprintln!("embedding Windows resources failed: {e}");
            std::process::exit(1);
        }
        println!("cargo:warning=thoxmail.exe built without icon/version resources: {e}");
    }
}
