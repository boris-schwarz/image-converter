use std::process::Command;

pub trait ConverterStrategy {
    fn convert_image(
        &self,
        input_path: &str,
        output_path: &String,
    ) -> Result<(), Box<dyn std::error::Error>>;
}

/// Converter using image-rs
pub struct ImageRsConverterStrategy;
impl ConverterStrategy for ImageRsConverterStrategy {
    fn convert_image(
        &self,
        input_path: &str,
        output_path: &String,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let img = image::open(input_path)?;
        let rgb_img = img.to_rgb8();
        let final_img = image::DynamicImage::ImageRgb8(rgb_img);
        final_img.save(output_path)?;
        Ok(())
    }
}

/// Converter using ffmpeg.exe
pub struct FfmpegConverterStrategy;
impl ConverterStrategy for FfmpegConverterStrategy {
    fn convert_image(
        &self,
        input_path: &str,
        output_path: &String,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // get path to bundled executable
        let mut exe_path: std::path::PathBuf = std::env::current_exe().unwrap();
        exe_path.pop(); // remove .exe file
        exe_path.push("bin");
        exe_path.push("ffmpeg.exe");

        // call ffmpeg
        let status = Command::new(exe_path)
            .args(&["-i", input_path, output_path])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()?;

        if status.success() {
            Ok(())
        } else {
            Err(format!("ffmpeg failed with exit code: {:?}", status.code()).into())
        }
    }
}

/// Image converter using any converter strategy
pub struct ImageConverter<T: ConverterStrategy> {
    converter_strategy: T,
}

impl<T: ConverterStrategy> ImageConverter<T> {
    pub fn new(converter_strategy: T) -> Self {
        Self { converter_strategy }
    }

    pub fn convert_image(
        &self,
        input_path: &str,
        output_path: &String,
    ) -> Result<(), Box<dyn std::error::Error>> {
        self.converter_strategy
            .convert_image(input_path, output_path)
    }
}
