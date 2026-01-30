use image_converter::{convert_multiple_images, file_extensions};
use inquire::Select;
use std::{env, process::Command};

mod cli_title;

fn main() {
    // get all cli arguments
    let mut file_paths: Vec<String> = env::args().collect();

    // output cli title
    cli_title::print();

    // check if more than 1 argument is provided
    if file_paths.len() <= 1 {
        println!("⚠️  0 images provided\n");
    } else {
        file_paths.remove(0);
        println!("🖼️ {} images provided\n", file_paths.len());

        // prompt user for output format
        let output_format: &str =
            match Select::new("Select output format:", file_extensions::allow_out()).prompt() {
                Ok(choice) => choice,
                Err(_) => file_extensions::default_extension(),
            };

        // loop args
        println!("");
        convert_multiple_images(file_paths, output_format);
    }

    // wait for user to press any key (debug only)
    let _ = Command::new("cmd.exe").arg("/c").arg("pause").status();
}
