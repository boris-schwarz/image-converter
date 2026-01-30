use std::path::Path;

use crate::converter::{FfmpegConverterStrategy, ImageConverter, ImageRsConverterStrategy};

mod converter;
pub mod file_extensions;
pub mod files;

// MARK: Public

pub fn convert_single_image(file_path: &String, output_format: &str) {
    println!("📄 {}", file_path);

    // check if file exists
    let file_exists: bool = files::file_exists(file_path);
    println!(
        " ├{} Checking if file exists",
        if file_exists { "🟢" } else { "🔴" }
    );

    // check if file is allowed image
    let is_allowed_image: bool = files::is_allowed_image(file_path);
    println!(
        " ├{} Checking if file extension is allowed",
        if is_allowed_image { "🟢" } else { "🔴" }
    );

    // checks if file is ok to convert
    let can_convert: bool = file_exists && is_allowed_image;

    // convert image
    if can_convert {
        let output_path = create_output_path(file_path, output_format);
        let result = if file_path.to_lowercase().ends_with(".heic") {
            let image_converter = ImageConverter::new(FfmpegConverterStrategy);
            image_converter.convert_image(file_path, &output_path)
        } else {
            let image_converter = ImageConverter::new(ImageRsConverterStrategy);
            image_converter.convert_image(file_path, &output_path)
        };
        match result {
            Ok(_) => {
                println!(" └✅ {}", output_path);
            }
            Err(e) => {
                println!(" └❌ Could not convert: {}", e);
            }
        };
    } else {
        println!(" └❌ Could not convert: See errors above");
    }
    println!("");
}

/// Converts multiple images
pub fn convert_multiple_images(file_paths: Vec<String>, output_format: &str) {
    for file_path in file_paths.iter() {
        convert_single_image(file_path, output_format);
    }
}

// MARK: Private

// Creates the output_path, based on the input_path
fn create_output_path(input_path: &str, output_format: &str) -> String {
    let file_path = Path::new(input_path);
    let file_name = file_path.file_name().unwrap_or_default();
    let parent_folder = file_path.parent().unwrap_or(Path::new(""));

    parent_folder
        .join(format!(
            "{}.converted.{}",
            file_name.to_string_lossy(),
            output_format
        ))
        .to_string_lossy()
        .to_string()
}
