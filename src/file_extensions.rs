/// Get a vector of allowed input file extensions
pub fn allow_in() -> Vec<&'static str> {
    // "hdr"    Format error encoding Hdr: hdr format currently only supports the `Rgb32F` color type
    // "ico"    The parameter is malformed: the image width must be `1..=256`, instead width 596 was provided
    // "exr"    Format error encoding OpenExr: writing color type Rgb8 not yet supported
    vec![
        "png", "jpg", "jpeg", "tiff", "gif", "bmp", "heic", "qoi", "tga", "webp",
    ]
}

/// Get a vector of allowed output file extensions
pub fn allow_out() -> Vec<&'static str> {
    allow_in()
        .iter()
        .filter(|&&ext| ext != "heic" && ext != "tiff")
        .copied()
        .collect()
}

/// Gets the default file extension, which is the first
/// item in the list of allowed output file extensions
pub fn default_extension() -> &'static str {
    allow_out()[0]
}
