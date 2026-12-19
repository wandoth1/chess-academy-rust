//! Gives the Windows executable its name, version and icon.

use std::{env, fs, path::Path};

#[path = "src/icon.rs"]
mod icon;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/icon.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let path = Path::new(&env::var("OUT_DIR").unwrap()).join("icon.ico");
    fs::write(&path, ico_file(&[16, 32, 48, 256])).unwrap();

    winresource::WindowsResource::new()
        .set_icon(path.to_str().unwrap())
        .set("ProductName", "Chess Academy Rust")
        .set("FileDescription", "Chess Academy Rust")
        .set("OriginalFilename", "ChessAcademy.exe")
        .set("InternalName", "ChessAcademy")
        .set("LegalCopyright", "Copyright (c) 2026 wandoth1. MIT License")
        .set_manifest(MANIFEST)
        .compile()
        .expect("the Windows SDK (rc.exe) is needed to add the icon");
}

/// States that the app runs with the user's own permissions.
const MANIFEST: &str = r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3">
    <security>
      <requestedPrivileges>
        <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
      </requestedPrivileges>
    </security>
  </trustInfo>
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1">
    <application>
      <supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
    </application>
  </compatibility>
</assembly>"#;

/// An .ico file with the icon drawn at each size, as 32-bit bitmaps.
fn ico_file(sizes: &[usize]) -> Vec<u8> {
    let mut header = vec![0, 0, 1, 0];
    header.extend((sizes.len() as u16).to_le_bytes());
    let mut images = Vec::new();
    for &size in sizes {
        // One bit per pixel, in rows of whole 32-bit words: unused, as the colors carry alpha.
        let mask = size.div_ceil(32) * 4 * size;
        let length = 40 + size * size * 4 + mask;
        let offset = 6 + 16 * sizes.len() + images.len();
        // A size of 256 is written as 0.
        header.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        header.extend((length as u32).to_le_bytes());
        header.extend((offset as u32).to_le_bytes());

        images.extend(40u32.to_le_bytes());
        images.extend((size as u32).to_le_bytes());
        images.extend((size as u32 * 2).to_le_bytes()); // colors and mask
        images.extend([1, 0, 32, 0]);
        images.extend([0; 24]);
        for row in icon::crown_rgba(size).chunks(size * 4).rev() {
            for pixel in row.chunks(4) {
                images.extend([pixel[2], pixel[1], pixel[0], pixel[3]]);
            }
        }
        images.extend(std::iter::repeat_n(0, mask));
    }
    header.extend(images);
    header
}
