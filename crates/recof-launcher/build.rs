//! Picks up whatever artwork the repository carries.
//!
//! `assets/artwork` is a slot. The launcher draws its own look when it is
//! empty, so a clone with nothing in it still builds and still runs. Put
//! a picture in it and the next build embeds it, with no code change
//! anywhere.
//!
//! Whoever fills it is responsible for having the right to publish what
//! they put there, which is why it is a slot and not a shipped set. What
//! this repository carries, and the permission behind it, is written down
//! in CREDITS.md at the root.

use std::path::Path;

/// The pictures the launcher knows what to do with.
const PIECES: &[(&str, &str)] = &[
    ("hero", "bundled_hero"),
    ("logo", "bundled_logo"),
    ("icon", "bundled_icon"),
];

/// Tried in this order. Photographs belong in a JPEG and anything that
/// needs transparency belongs in a PNG, so the slot takes both rather
/// than forcing a picture into the wrong container.
const EXTENSIONS: &[&str] = &["png", "jpg", "jpeg"];

fn main() {
    let dir = Path::new("assets/artwork");
    let out = std::env::var("OUT_DIR").expect("cargo always sets OUT_DIR");
    let out = Path::new(&out);

    // Declared so a build with none of them set does not warn about an
    // unexpected cfg name.
    for (_, flag) in PIECES {
        println!("cargo::rustc-check-cfg=cfg({flag})");
    }

    println!("cargo::rerun-if-changed=assets/artwork");

    for (name, flag) in PIECES {
        let found = EXTENSIONS
            .iter()
            .map(|extension| dir.join(format!("{name}.{extension}")))
            .inspect(|path| println!("cargo::rerun-if-changed={}", path.display()))
            .find(|path| path.is_file());

        let Some(path) = found else { continue };

        // Copied under one name so the include does not have to know
        // which container the picture arrived in. The decoder sniffs the
        // format from the bytes, so it does not care either.
        let staged = out.join(name);
        std::fs::copy(&path, &staged)
            .unwrap_or_else(|error| panic!("{} could not be staged: {error}", path.display()));

        println!("cargo::rustc-cfg={flag}");
        println!(
            "cargo::warning=bundling {} into the launcher",
            path.display()
        );
    }

    embed_windows_icon(dir, out);
}

/// The executable's own icon, the one Explorer, the taskbar pin and the
/// shortcuts show. On Windows, `assets/artwork/icon.ico` is written into
/// a resource file, which the linker takes as it is, so the build needs
/// no resource compiler and no extra crate. With no `.ico` the
/// executable keeps the generic icon, as before.
fn embed_windows_icon(dir: &Path, out: &Path) {
    let ico = dir.join("icon.ico");
    println!("cargo::rerun-if-changed={}", ico.display());

    let windows = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows");
    let msvc = std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    if !(windows && msvc) {
        return;
    }
    let Ok(bytes) = std::fs::read(&ico) else {
        return;
    };
    let resource = icon_resource(&bytes)
        .unwrap_or_else(|error| panic!("{} is not a usable icon: {error}", ico.display()));
    let path = out.join("icon.res");
    std::fs::write(&path, resource)
        .unwrap_or_else(|error| panic!("{} could not be written: {error}", path.display()));
    println!("cargo::rustc-link-arg-bins={}", path.display());
}

/// RT_ICON and RT_GROUP_ICON, the two resource types an icon is made of.
const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;

/// Turns an `.ico` file into a `.res` file: each image becomes an
/// RT_ICON resource, and one RT_GROUP_ICON lists them, the way a resource
/// compiler lays out an ICON statement.
fn icon_resource(ico: &[u8]) -> Result<Vec<u8>, String> {
    let u16_at = |at: usize| {
        ico.get(at..at + 2)
            .map(|bytes| u16::from_le_bytes([bytes[0], bytes[1]]))
            .ok_or_else(|| "the file is cut short".to_owned())
    };
    let u32_at = |at: usize| {
        ico.get(at..at + 4)
            .map(|bytes| u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
            .ok_or_else(|| "the file is cut short".to_owned())
    };
    if u16_at(0)? != 0 || u16_at(2)? != 1 {
        return Err("it does not start like an icon file".to_owned());
    }
    let count = u16_at(4)?;
    if count == 0 {
        return Err("it holds no image".to_owned());
    }

    let mut res = Vec::new();
    // Every resource file starts with an empty entry.
    resource(&mut res, 0, 0, 0, &[]);

    let mut group = Vec::new();
    group.extend(0u16.to_le_bytes());
    group.extend(1u16.to_le_bytes());
    group.extend(count.to_le_bytes());
    for index in 0..count {
        let entry = 6 + 16 * index as usize;
        let head = ico
            .get(entry..entry + 16)
            .ok_or_else(|| "the directory is cut short".to_owned())?;
        let size = u32_at(entry + 8)?;
        let offset = u32_at(entry + 12)? as usize;
        let image = ico
            .get(offset..offset + size as usize)
            .ok_or_else(|| "an image runs past the end".to_owned())?;
        let id = index + 1;
        // Moveable and discardable, as a resource compiler marks them.
        resource(&mut res, RT_ICON, id, 0x1010, image);

        // Width, height, colours and the reserved byte as they are; one
        // plane; the bit count; the size; and the id instead of an offset.
        group.extend(&head[..4]);
        group.extend(1u16.to_le_bytes());
        group.extend(&head[6..8]);
        group.extend(size.to_le_bytes());
        group.extend(id.to_le_bytes());
    }
    resource(&mut res, RT_GROUP_ICON, 1, 0x1030, &group);
    Ok(res)
}

/// Appends one resource: its header, with the type and the name as
/// numbers, then its data, padded to four bytes.
fn resource(res: &mut Vec<u8>, kind: u16, name: u16, flags: u16, data: &[u8]) {
    res.extend((data.len() as u32).to_le_bytes());
    res.extend(32u32.to_le_bytes());
    res.extend([0xff, 0xff]);
    res.extend(kind.to_le_bytes());
    res.extend([0xff, 0xff]);
    res.extend(name.to_le_bytes());
    res.extend(0u32.to_le_bytes()); // data version
    res.extend(flags.to_le_bytes());
    res.extend(0u16.to_le_bytes()); // language: neutral
    res.extend(0u32.to_le_bytes()); // version
    res.extend(0u32.to_le_bytes()); // characteristics
    res.extend(data);
    while res.len() % 4 != 0 {
        res.push(0);
    }
}
