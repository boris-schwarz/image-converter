use crate::file_extensions;
use std::path::Path;

/// Checks if a file exists
pub fn file_exists(file_path: &String) -> bool {
    Path::new(file_path).exists()
}

/// Checks if the file ending is allowed
pub fn is_allowed_image(file_path: &String) -> bool {
    file_extensions::allow_in()
        .iter()
        .any(|ending| file_path.to_lowercase().ends_with(ending))
}
