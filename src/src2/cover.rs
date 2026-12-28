use crate::library;
use crate::models::UserData;
use base64::Engine;
use image::{GenericImageView, ImageFormat};
use std::fs;
use std::path::{Path, PathBuf};

pub fn copy_cover_image(source: &str, data_path: &Path, game_id: &str) -> Result<String, String> {
    let source_path = Path::new(source);
    let bytes = fs::read(source_path)
        .map_err(|error| format!("Failed to read cover image {}: {error}", source))?;
    let format = image::guess_format(&bytes)
        .map_err(|error| format!("Cover image {} is not a supported image: {error}", source))?;
    let image = image::load_from_memory_with_format(&bytes, format)
        .map_err(|error| format!("Failed to decode cover image {}: {error}", source))?;

    if image.dimensions() != (900, 600) && image.dimensions() != (600, 900) {
        return Err(format!(
            "Cover image must be 900x600 or 600x900 pixels; got {}x{}.",
            image.width(),
            image.height()
        ));
    }

    let extension = match format {
        ImageFormat::Png => "png",
        ImageFormat::Gif => "gif",
        ImageFormat::WebP => "webp",
        ImageFormat::Bmp => "bmp",
        _ => "jpg",
    };
    let app_dir = data_path.parent().unwrap_or_else(|| Path::new("."));
    let covers_dir = app_dir.join("covers");
    fs::create_dir_all(&covers_dir)
        .map_err(|error| format!("Failed to create {}: {error}", covers_dir.display()))?;

    let relative = format!("covers/{game_id}.{extension}");
    let destination = app_dir.join(&relative);
    fs::copy(source_path, &destination).map_err(|error| {
        format!(
            "Failed to copy cover image to {}: {error}",
            destination.display()
        )
    })?;

    Ok(relative)
}

pub fn remove_cover_file(data_path: &Path, cover: &str) {
    if cover.is_empty() || cover.starts_with("data:") {
        return;
    }
    let app_dir = data_path.parent().unwrap_or_else(|| Path::new("."));
    let path = app_dir.join(cover);
    let _ = fs::remove_file(path);
}

pub fn display_selected_cover(data: &UserData, data_path: &Path) -> Result<(), String> {
    if data.games.is_empty() {
        println!("The library is empty.");
        return Ok(());
    }

    library::print_library(data);
    let selection = library::read_line("Enter game number or ID")?;
    let index = library::find_game_index(data, &selection)?;
    let game = &data.games[index];

    if game.cover.is_empty() {
        println!("{} does not have a cover image.", game.name);
        return Ok(());
    }

    let image = load_cover(data_path, &game.cover)?;
    render_image(&image);
    println!("\nCover for {}", game.name);
    Ok(())
}

fn load_cover(data_path: &Path, cover: &str) -> Result<image::DynamicImage, String> {
    if let Some(base64_data) = cover.strip_prefix("data:image/") {
        let (_, encoded) = base64_data
            .split_once(",")
            .ok_or_else(|| "Invalid Base64 cover data URI.".to_string())?;
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(encoded)
            .map_err(|error| format!("Failed to decode cover image: {error}"))?;
        return image::load_from_memory(&bytes)
            .map_err(|error| format!("Failed to decode cover image: {error}"));
    }

    let path = resolve_cover_path(data_path, cover);
    image::open(&path)
        .map_err(|error| format!("Failed to read cover image {}: {error}", path.display()))
}

fn resolve_cover_path(data_path: &Path, cover: &str) -> PathBuf {
    let cover_path = Path::new(cover);
    if cover_path.is_absolute() {
        cover_path.to_path_buf()
    } else {
        data_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join(cover_path)
    }
}

fn render_image(image: &image::DynamicImage) {
    if terminal_supports_color() {
        render_ansi(image);
    } else {
        render_ascii(image);
    }
}

fn terminal_supports_color() -> bool {
    std::env::var_os("NO_COLOR").is_none()
        && (std::env::var_os("COLORTERM").is_some()
            || std::env::var_os("WT_SESSION").is_some()
            || std::env::var_os("TERM_PROGRAM").is_some()
            || std::env::var_os("ANSICON").is_some())
}

fn render_ansi(image: &image::DynamicImage) {
    const WIDTH: u32 = 48;
    const HEIGHT: u32 = 32;

    let resized = image.thumbnail(WIDTH, HEIGHT);
    let x_padding = (WIDTH.saturating_sub(resized.width())) / 2;
    let y_padding = (HEIGHT.saturating_sub(resized.height())) / 2;
    let image_width = resized.width();
    let image_height = resized.height();

    for y in (0..HEIGHT).step_by(2) {
        for x in 0..WIDTH {
            let top = if y >= y_padding
                && y < y_padding + image_height
                && x >= x_padding
                && x < x_padding + image_width
            {
                resized.get_pixel(x - x_padding, y - y_padding).0
            } else {
                [16, 16, 16, 255]
            };
            let bottom = if y + 1 >= y_padding
                && y + 1 < y_padding + image_height
                && x >= x_padding
                && x < x_padding + image_width
            {
                resized.get_pixel(x - x_padding, y + 1 - y_padding).0
            } else {
                [16, 16, 16, 255]
            };

            print!(
                "\x1b[38;2:{};{};{}m\x1b[48;2:{};{};{}m\u{2580}",
                top[0], top[1], top[2], bottom[0], bottom[1], bottom[2]
            );
        }
        println!("\x1b[0m");
    }
}

fn render_ascii(image: &image::DynamicImage) {
    const WIDTH: u32 = 48;
    const HEIGHT: u32 = 32;
    const SHADES: [char; 10] = [' ', '.', ':', '-', '=', '+', '*', '#', '%', '@'];

    let resized = image.thumbnail(WIDTH, HEIGHT).to_rgb8();
    let x_padding = (WIDTH.saturating_sub(resized.width())) / 2;
    let y_padding = (HEIGHT.saturating_sub(resized.height())) / 2;

    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let pixel = if x >= x_padding
                && x < x_padding + resized.width()
                && y >= y_padding
                && y < y_padding + resized.height()
            {
                resized.get_pixel(x - x_padding, y - y_padding).0
            } else {
                [16, 16, 16]
            };
            let luminance =
                (0.2126 * pixel[0] as f32 + 0.7152 * pixel[1] as f32 + 0.0722 * pixel[2] as f32)
                    / 255.0;
            let index =
                ((luminance * (SHADES.len() - 1) as f32).round() as usize).min(SHADES.len() - 1);
            print!("{}", SHADES[index]);
        }
        println!();
    }
}
