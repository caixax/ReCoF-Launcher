//! The sidebar's pictures: icons from the Tango Desktop Project, which
//! are in the public domain, and a trophy drawn for the launcher in the
//! same style. Where they come from is in `assets/tango/README.txt`.

use egui::{Color32, Rect, TextureHandle, TextureId, TextureOptions};

/// One picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Picture {
    /// input-gaming: the main screen.
    Game,
    /// preferences-desktop: the launch options.
    Options,
    /// The trophy: the achievements.
    Trophy,
    /// preferences-system: maintenance.
    Tools,
    /// accessories-text-editor: reporting a problem.
    Report,
    /// folder: the install folder.
    Folder,
    /// applications-system: the settings.
    Settings,
}

impl Picture {
    pub const ALL: [Picture; 7] = [
        Picture::Game,
        Picture::Options,
        Picture::Trophy,
        Picture::Tools,
        Picture::Report,
        Picture::Folder,
        Picture::Settings,
    ];

    fn png(self) -> &'static [u8] {
        match self {
            Picture::Game => include_bytes!("../assets/tango/input-gaming.png"),
            Picture::Options => include_bytes!("../assets/tango/preferences-desktop.png"),
            Picture::Trophy => include_bytes!("../assets/tango/trophy.png"),
            Picture::Tools => include_bytes!("../assets/tango/preferences-system.png"),
            Picture::Report => include_bytes!("../assets/tango/accessories-text-editor.png"),
            Picture::Folder => include_bytes!("../assets/tango/folder.png"),
            Picture::Settings => include_bytes!("../assets/tango/applications-system.png"),
        }
    }

    /// The picture decoded.
    fn image(self) -> Result<egui::ColorImage, image::ImageError> {
        let decoded = image::load_from_memory_with_format(self.png(), image::ImageFormat::Png)?;
        let rgba = decoded.to_rgba8();
        let size = [rgba.width() as usize, rgba.height() as usize];
        Ok(egui::ColorImage::from_rgba_unmultiplied(
            size,
            rgba.as_raw(),
        ))
    }
}

/// The pictures as textures, made once at start up.
pub struct Pictures {
    textures: Vec<(Picture, TextureHandle)>,
}

impl Pictures {
    pub fn load(ctx: &egui::Context) -> Pictures {
        let mut textures = Vec::new();
        for picture in Picture::ALL {
            match picture.image() {
                Ok(image) => textures.push((
                    picture,
                    ctx.load_texture(
                        format!("picture-{picture:?}"),
                        image,
                        TextureOptions::LINEAR,
                    ),
                )),
                Err(error) => log::warn!("the picture {picture:?} could not be read: {error}"),
            }
        }
        Pictures { textures }
    }

    /// The texture of a picture, if it loaded.
    pub fn id(&self, picture: Picture) -> Option<TextureId> {
        self.textures
            .iter()
            .find(|(each, _)| *each == picture)
            .map(|(_, texture)| texture.id())
    }
}

/// Draws a picture into a rectangle; dimmed by `tint`.
pub fn paint(painter: &egui::Painter, texture: Option<TextureId>, rect: Rect, tint: Color32) {
    if let Some(texture) = texture {
        painter.image(
            texture,
            rect,
            Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            tint,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_picture_is_a_32_pixel_square() {
        for picture in Picture::ALL {
            let image = picture.image().expect("decodes");
            assert_eq!(image.size, [32, 32], "{picture:?}");
            // Not an empty square: something is drawn.
            assert!(
                image.pixels.iter().any(|pixel| pixel.a() > 200),
                "{picture:?} is empty"
            );
        }
    }

    #[test]
    fn the_pictures_say_where_they_come_from() {
        let readme = include_str!("../assets/tango/README.txt");
        for file in [
            "input-gaming.png",
            "preferences-desktop.png",
            "preferences-system.png",
            "accessories-text-editor.png",
            "folder.png",
            "applications-system.png",
            "trophy.png",
        ] {
            assert!(readme.contains(file), "{file} is not in the README");
        }
        let copying = include_str!("../assets/tango/COPYING");
        assert!(copying.contains("Public Domain"));
    }
}
