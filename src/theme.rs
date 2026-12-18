//! Shared in-game typography and palette. Embedded, licensed font subsets
//! avoid network or asset-server dependencies on desktop and WASM.
use bevy::prelude::*;

pub const INK: Color = Color::srgb(0.055, 0.075, 0.083);
pub const PANEL: Color = Color::srgba(0.047, 0.065, 0.073, 0.95);
pub const IVORY: Color = Color::srgb(0.94, 0.91, 0.84);
pub const MUTED: Color = Color::srgb(0.73, 0.77, 0.76);
pub const GOLD: Color = Color::srgb(0.88, 0.73, 0.46);
pub const LINE: Color = Color::srgb(0.27, 0.33, 0.33);
pub const LIVING: Color = Color::srgb(0.47, 0.88, 0.71);
pub const HOLLOW: Color = Color::srgb(0.82, 0.63, 0.99);
pub const VITALITY: Color = Color::srgb(0.93, 0.43, 0.36);
pub const STAMINA: Color = Color::srgb(0.89, 0.73, 0.39);

#[derive(Component)]
pub(crate) struct DisplayFont;

pub(crate) fn apply_fonts(
    mut fonts: ResMut<Assets<Font>>,
    mut text: Query<(&mut TextFont, Option<&DisplayFont>)>,
) {
    let sans = fonts.add(
        Font::try_from_bytes(include_bytes!("../assets/fonts/CourtSans.ttf").to_vec())
            .expect("bundled CourtSans font"),
    );
    let serif = fonts.add(
        Font::try_from_bytes(include_bytes!("../assets/fonts/CourtSerif.ttf").to_vec())
            .expect("bundled CourtSerif font"),
    );
    for (mut font, display) in &mut text {
        font.font = if display.is_some() {
            serif.clone()
        } else {
            sans.clone()
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn luminance(c: Color) -> f32 {
        let c = c.to_linear();
        c.red * 0.2126 + c.green * 0.7152 + c.blue * 0.0722
    }
    #[test]
    fn text_colors_contrast_with_menu_ink() {
        for color in [IVORY, MUTED, GOLD, LIVING, HOLLOW, VITALITY, STAMINA] {
            let ratio = (luminance(color) + 0.05) / (luminance(INK) + 0.05);
            assert!(ratio >= 4.5, "contrast = {ratio}");
        }
    }
    #[test]
    fn embedded_font_faces_parse() {
        for bytes in [
            include_bytes!("../assets/fonts/CourtSans.ttf").as_slice(),
            include_bytes!("../assets/fonts/CourtSerif.ttf").as_slice(),
        ] {
            assert!(Font::try_from_bytes(bytes.to_vec()).is_ok());
        }
    }
}
