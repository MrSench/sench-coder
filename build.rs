#[cfg(target_os = "windows")]
fn main() {
    // Embed the Sench Coder icon into the Windows executable's resources.
    // manifest_optional: the icon is cosmetic, so a missing resource compiler
    // must not fail the build.
    embed_resource::compile("assets/app-icons/SenchCoder.rc", embed_resource::NONE)
        .manifest_optional()
        .unwrap();
    println!("cargo:rerun-if-changed=assets/app-icons/SenchCoder.rc");
    println!("cargo:rerun-if-changed=assets/app-icons/SenchCoder.ico");
}

#[cfg(not(target_os = "windows"))]
fn main() {}
