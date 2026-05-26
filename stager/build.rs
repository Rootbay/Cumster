fn main() {
    // Re-run if stager config env vars change
    println!("cargo:rerun-if-env-changed=STAGER_URL");
    println!("cargo:rerun-if-env-changed=STAGER_KEY");
    println!("cargo:rerun-if-env-changed=STAGER_EXEC_METHOD");
    println!("cargo:rerun-if-env-changed=STAGER_SLEEP_SECS");
    println!("cargo:rerun-if-env-changed=STAGER_JITTER_SECS");
    println!("cargo:rerun-if-env-changed=STAGER_HOST_HEADER");
    println!("cargo:rerun-if-env-changed=STAGER_USER_AGENT");

    if std::env::var("STAGER_DEBUG").unwrap_or_default() == "1" {
        println!("cargo:rustc-cfg=stager_debug");
    }

    // Stager keys and settings are now patched dynamically into the compiled binary via template patching.

    // Prevent PDB path leaks in release builds
    if std::env::var("PROFILE").unwrap_or_default() == "release" {
        println!("cargo:rustc-link-arg=/DEBUG:NONE");
        println!("cargo:rustc-link-arg=/EMITPDB:NO");
    }

    // PE metadata — Windows only
    #[cfg(target_os = "windows")]
    {
        println!("cargo:rerun-if-env-changed=PE_FILE_DESCRIPTION");
        println!("cargo:rerun-if-env-changed=PE_PRODUCT_NAME");
        println!("cargo:rerun-if-env-changed=PE_COMPANY_NAME");
        println!("cargo:rerun-if-env-changed=PE_FILE_VERSION");
        println!("cargo:rerun-if-env-changed=PE_ICON_PATH");

        let mut res = winresource::WindowsResource::new();

        // Avoid Windows UAC elevation heuristics triggering on the word "stager"
        res.set_manifest(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
</assembly>
"#);

        if let Ok(desc) = std::env::var("PE_FILE_DESCRIPTION") {
            res.set("FileDescription", &desc);
        } else {
            res.set("FileDescription", "Windows Update Service");
        }

        if let Ok(name) = std::env::var("PE_PRODUCT_NAME") {
            res.set("ProductName", &name);
        } else {
            res.set("ProductName", "Microsoft Windows");
        }

        if let Ok(company) = std::env::var("PE_COMPANY_NAME") {
            res.set("CompanyName", &company);
        } else {
            res.set("CompanyName", "Microsoft Corporation");
        }

        if let Ok(version) = std::env::var("PE_FILE_VERSION") {
            res.set("FileVersion", &version);
        } else {
            res.set("FileVersion", "10.0.0.0");
        }

        if let Ok(icon_path) = std::env::var("PE_ICON_PATH")
            && std::path::Path::new(&icon_path).exists()
        {
            res.set_icon(&icon_path);
        }

        if let Err(e) = res.compile() {
            eprintln!("cargo:warning=Failed to compile Windows resources: {e}");
        }
    }
}
