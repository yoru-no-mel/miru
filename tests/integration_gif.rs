use std::io::{Cursor, Write};

use image::codecs::gif::{GifEncoder, Repeat};
use image::{Delay, Frame, Rgba, RgbaImage};
use miru::source::{decode_bytes, decode_bytes_full, open_source};

fn animated_gif() -> Vec<u8> {
    let mut bytes = Vec::new();
    {
        let mut encoder = GifEncoder::new(&mut bytes);
        encoder.set_repeat(Repeat::Infinite).unwrap();
        for (color, delay) in [([255, 0, 0, 255], 50), ([0, 0, 255, 255], 120)] {
            encoder
                .encode_frame(Frame::from_parts(
                    RgbaImage::from_pixel(3, 2, Rgba(color)),
                    0,
                    0,
                    Delay::from_numer_denom_ms(delay, 1),
                ))
                .unwrap();
        }
    }
    bytes
}

#[test]
fn gif_preserves_frames_delays_and_full_resolution_animation() {
    let bytes = animated_gif();
    for image in [decode_bytes(&bytes).unwrap(), decode_bytes_full(&bytes).unwrap()] {
        assert_eq!((image.width, image.height), (3, 2));
        assert_eq!(image.frames.len(), 2);
        assert_eq!(image.frames[0].delay.as_millis(), 50);
        assert_eq!(image.frames[1].delay.as_millis(), 120);
        assert_eq!(&image.frames[0].rgba[..4], &[255, 0, 0, 255]);
        assert_eq!(&image.frames[1].rgba[..4], &[0, 0, 255, 255]);
        assert_eq!(image.rgba, image.frames[0].rgba);
        assert_eq!(image.byte_len(), 3 * 2 * 4 * 3);
    }
}

#[test]
fn gif_opens_from_files_folders_and_archives() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("animated.GIF");
    let bytes = animated_gif();
    std::fs::write(&path, &bytes).unwrap();
    for path in [path.as_path(), dir.path()] {
        let (source, cursor) = open_source(path).unwrap();
        assert_eq!(source.load(cursor).unwrap().frames.len(), 2);
    }

    let archive = dir.path().join("images.cbz");
    let mut zip = zip::ZipWriter::new(std::fs::File::create(&archive).unwrap());
    zip.start_file("images/animated.gif", zip::write::SimpleFileOptions::default())
        .unwrap();
    zip.write_all(&bytes).unwrap();
    zip.finish().unwrap();
    let (source, cursor) = open_source(&archive).unwrap();
    assert_eq!(source.load(cursor).unwrap().frames.len(), 2);
}

#[test]
fn single_frame_gif_stays_a_still_image() {
    let mut bytes = Cursor::new(Vec::new());
    RgbaImage::from_pixel(2, 2, Rgba([10, 20, 30, 255]))
        .write_to(&mut bytes, image::ImageFormat::Gif)
        .unwrap();
    let image = decode_bytes(bytes.get_ref()).unwrap();
    assert_eq!((image.width, image.height), (2, 2));
    assert!(image.frames.is_empty());
}

#[test]
fn sample_brandbird_gif_decodes() {
    // Local user-provided sample is intentionally not required in CI.
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("image-test/brandbird.gif");
    if !path.exists() {
        return;
    }
    let (source, cursor) = open_source(&path).unwrap();
    let image = source.load(cursor).unwrap();
    assert!(image.frames.len() > 1);
    for frame in image.frames.iter() {
        assert_eq!(frame.rgba.len(), image.width as usize * image.height as usize * 4);
        assert!(!frame.delay.is_zero());
    }
}
