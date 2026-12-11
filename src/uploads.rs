//! The pictures people upload, an account's avatar the template's one:
//! checked and made into what the pages show, on the server, with fixed
//! settings, and kept outside the site's folder (`settings.uploads.path`).
//! Only the picture the pages show is kept, never the upload. As an islands
//! app on this stack keeps its photos.
//!
//! - The browser shrinks a large photo before it goes ([`SHRINK_SIDE`],
//!   [`SHRINK_UNDER`], the `shrink` in src/islands.rs), so a phone's 4 to 8
//!   MB photo doesn't go up over mobile data. Where no WASM runs, the
//!   original goes, up to [`MAX_BYTES`].
//! - The server decodes whatever comes, that being its check: a JPEG, a
//!   PNG or a WebP, at most [`MAX_SIDE`] pixels a side, so no picture takes
//!   the server's memory to decode. It turns it upright by its EXIF, cuts
//!   the middle square, makes it [`AVATAR_SIDE`] pixels and saves it as a
//!   JPEG on white ([`avatar`]). A picture that would take more than
//!   [`MAX_DECODED`] decoded is refused from its header. The work runs off
//!   the async threads, [`AT_ONCE`] uploads at most, the rest waiting
//!   before their bodies are read ([`Place`]).
//! - An avatar's file kept, its row set and the old file taken away run
//!   one at a time, in a task of their own ([`in_turn`]), an account's
//!   deletion with them.
//! - The file is named by its contents' hash ([`name_of`]), so a new avatar
//!   has a new address and every file can be cached for a year
//!   ([`PREFIX`], controllers/uploads.rs).

use std::{
    io::Cursor,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use image::{
    DynamicImage, ImageDecoder, ImageReader, Limits, Rgb, RgbImage, codecs::jpeg::JpegEncoder,
    imageops::FilterType,
};
use loco_rs::{Error, Result};
use sha2::{Digest, Sha256};
use tokio::{
    io::AsyncWriteExt,
    sync::{Mutex, Semaphore, SemaphorePermit},
};

use crate::{after, settings::UploadsSettings};

/// The largest upload taken, in bytes: the upload's body limit too.
pub const MAX_BYTES: usize = 10_000_000;

/// The most pixels a side of the upload may have.
pub const MAX_SIDE: u32 = 6_000;

/// The most a picture may take decoded, in bytes, checked before a pixel
/// is read: an 8-bit one with transparency at [`MAX_SIDE`] a side, about
/// 144 MB. `image` holds only the sides to the limits, never the bytes a
/// 16-bit picture takes, twice that.
pub const MAX_DECODED: u64 = MAX_SIDE as u64 * MAX_SIDE as u64 * 4;

/// How many uploads are read and made at once: the rest wait for a place
/// before their bodies are read.
pub const AT_ONCE: usize = 4;

/// The places [`AT_ONCE`] gives.
static PLACES: Semaphore = Semaphore::const_new(AT_ONCE);

/// What a picture too large to decode is told: a 16-bit one near the
/// largest sides.
pub const TOO_DEEP: &str =
    "That picture is too large to work on. Save it as a JPEG and send it again.";

/// An avatar's side, in pixels: twice the largest it is shown at.
pub const AVATAR_SIDE: u32 = 256;

/// What the browser shrinks a picture to before it goes: its longer side
/// at most this.
pub const SHRINK_SIDE: u32 = 1_024;

/// The bytes the browser brings a shrunk picture under.
pub const SHRINK_UNDER: u32 = 1_000_000;

/// The JPEG's quality: the one setting, fixed.
const QUALITY: u8 = 85;

/// The folder the avatars live in, under the uploads' folder.
const AVATARS: &str = "avatars";

/// Where an avatar is served, its file's name after it.
pub const PREFIX: &str = "/uploads/avatars/";

/// What an upload that isn't taken is told.
pub const NOT_A_PICTURE: &str =
    "That isn't a picture we can use. Send a JPEG, PNG or WebP photo, at most 6000 pixels a side.";

/// The writes so far, each file's own number while it is written ([`keep`]).
static PARTS: AtomicU64 = AtomicU64::new(0);

/// What an upload over [`MAX_BYTES`] is told: one the browser couldn't
/// shrink, or sent where no WASM runs.
pub const TOO_LARGE: &str = "That picture is over 10 MB. Send a smaller one.";

/// The avatars' folder, made when missing: at boot, so a server that may
/// not write there says so at once.
///
/// # Errors
/// The folder can't be made.
pub fn avatars_folder(settings: &UploadsSettings) -> Result<PathBuf> {
    let folder = settings.path.join(AVATARS);
    std::fs::create_dir_all(&folder).map_err(|e| {
        Error::Message(format!(
            "the uploads' folder `{}` can't be made (settings.uploads.path): {e}",
            folder.display()
        ))
    })?;
    Ok(folder)
}

/// `upload` made into an avatar: decoded, upright, its middle square at
/// [`AVATAR_SIDE`], a JPEG on white. Slow work: run it through
/// [`make_avatar`].
///
/// # Errors
/// [`NOT_A_PICTURE`]: not a JPEG, PNG or WebP that decodes within
/// [`MAX_SIDE`]. [`TOO_DEEP`]: more than [`MAX_DECODED`] to decode.
pub fn avatar(upload: &[u8]) -> std::result::Result<Vec<u8>, &'static str> {
    let mut reader = ImageReader::new(Cursor::new(upload))
        .with_guessed_format()
        .map_err(|_| NOT_A_PICTURE)?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SIDE);
    limits.max_image_height = Some(MAX_SIDE);
    reader.limits(limits);
    let mut decoder = reader.into_decoder().map_err(|_| NOT_A_PICTURE)?;
    // The bytes it takes decoded, held to the most before a pixel is read.
    if decoder.total_bytes() > MAX_DECODED {
        return Err(TOO_DEEP);
    }
    let orientation = decoder.orientation().map_err(|_| NOT_A_PICTURE)?;
    let mut picture = DynamicImage::from_decoder(decoder).map_err(|_| NOT_A_PICTURE)?;
    picture.apply_orientation(orientation);

    let side = picture.width().min(picture.height());
    let square = picture.crop_imm(
        (picture.width() - side) / 2,
        (picture.height() - side) / 2,
        side,
        side,
    );
    let length = AVATAR_SIDE.min(side);
    let small = square
        .resize_exact(length, length, FilterType::Lanczos3)
        .to_rgba8();
    // On white: a PNG's transparent parts would turn black in a JPEG.
    let on_white = RgbImage::from_fn(length, length, |x, y| {
        let [r, g, b, a] = small.get_pixel(x, y).0;
        let over = |channel: u8| {
            let mixed = (u16::from(channel) * u16::from(a) + 255 * (255 - u16::from(a))) / 255;
            u8::try_from(mixed).unwrap_or(u8::MAX)
        };
        Rgb([over(r), over(g), over(b)])
    });
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, QUALITY)
        .encode_image(&on_white)
        .map_err(|_| NOT_A_PICTURE)?;
    Ok(jpeg)
}

/// A place among the uploads at once ([`AT_ONCE`]), given back when
/// dropped.
#[derive(Debug)]
pub struct Place {
    _permit: SemaphorePermit<'static>,
}

impl Place {
    /// The next free place, waited for.
    ///
    /// # Errors
    /// The places were closed, which they never are.
    pub async fn wait() -> Result<Self> {
        let permit = PLACES
            .acquire()
            .await
            .map_err(|e| Error::Message(format!("uploads: {e}")))?;
        Ok(Self { _permit: permit })
    }
}

/// An avatar made: its JPEG, and its file's name ([`name_of`]).
#[derive(Debug)]
pub struct Avatar {
    pub jpeg: Vec<u8>,
    pub name: String,
}

/// [`avatar`] and its name's hash on a blocking thread, none of it on the
/// async threads, the upload's [`Place`] going with its bytes: given back
/// when the work ends, not when the request waiting for it does.
///
/// # Errors
/// The blocking task was lost; a refusal is the inner `Err`.
pub async fn make_avatar(
    place: Place,
    upload: Vec<u8>,
) -> Result<std::result::Result<Avatar, &'static str>> {
    tokio::task::spawn_blocking(move || {
        let made = avatar(&upload).map(|jpeg| {
            let name = name_of(&jpeg);
            Avatar { jpeg, name }
        });
        drop((upload, place));
        made
    })
    .await
    .map_err(Error::wrap)
}

/// One avatar's save or one account's deletion at a time ([`in_turn`]).
static TURN: Mutex<()> = Mutex::const_new(());

/// `work` in the uploads' turn and a task of its own: an avatar's file
/// kept, its row set and the one it replaced taken away, or an account
/// deleted with its file. One at a time, so a file one save keeps is never
/// taken away by another; a task (src/after.rs), so a request dropped or
/// timed out never leaves it half done, and a stop waits for it.
///
/// # Errors
/// The task was lost.
pub async fn in_turn<T: Send + 'static>(
    work: impl Future<Output = T> + Send + 'static,
) -> Result<T> {
    after::spawn(async move {
        let _turn = TURN.lock().await;
        work.await
    })
    .await
    .map_err(|e| Error::Message(format!("uploads: a save's task was lost: {e}")))
}

/// A file's name from its contents: their SHA-256 as hex, the JPEG's
/// ending. The same picture is one file, whoever sent it.
#[must_use]
pub fn name_of(jpeg: &[u8]) -> String {
    format!("{:x}.jpg", Sha256::digest(jpeg))
}

/// Whether `name` is one [`name_of`] makes: the only names served, so no
/// address reaches outside the folder.
#[must_use]
pub fn is_name(name: &str) -> bool {
    name.strip_suffix(".jpg").is_some_and(|hash| {
        hash.len() == 64
            && hash
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    })
}

/// `avatar` kept in `folder` by its name, unless it is there already.
/// Written under a name of its own first, on the disk, then renamed
/// ([`write_whole`]), so a file by its hash is always whole: one cut short
/// by a full disk or a power cut would otherwise stay, found there the
/// next time, and be cached for a year.
/// Each write's own name ([`PARTS`]), so two sending the same picture at
/// once never write into one file. Called in [`in_turn`].
///
/// # Errors
/// The file can't be written.
pub async fn keep(folder: &Path, avatar: &Avatar) -> std::io::Result<()> {
    let name = &avatar.name;
    let path = folder.join(name);
    if !tokio::fs::try_exists(&path).await? {
        let number = PARTS.fetch_add(1, Ordering::Relaxed);
        let part = folder.join(format!(".{name}.{number}.part"));
        write_whole(&part, &path, &avatar.jpeg).await?;
    }
    Ok(())
}

/// `bytes` written to `part`, on the disk, then renamed to `path`: a
/// rename can reach the disk before the bytes it names, so without the
/// sync a power cut could leave `path` short. A failure takes the part
/// away. `flush` first, since tokio's `sync_all` drops a failed write's
/// error.
async fn write_whole(part: &Path, path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let written = async {
        let mut file = tokio::fs::File::create(part).await?;
        file.write_all(bytes).await?;
        file.flush().await?;
        file.sync_all().await?;
        tokio::fs::rename(part, path).await
    }
    .await;
    if written.is_err()
        && let Err(e) = tokio::fs::remove_file(part).await
        && e.kind() != std::io::ErrorKind::NotFound
    {
        tracing::warn!(error = %e, part = %part.display(), "uploads: a failed write's part left");
    }
    // The rename on the disk too, before a row names the file; the file is
    // whole already, so a folder that can't be synced fails no save.
    if written.is_ok()
        && let Some(folder) = path.parent()
        && let Err(e) = sync_folder(folder).await
    {
        tracing::warn!(error = %e, folder = %folder.display(), "uploads: the folder not synced");
    }
    written
}

/// `folder`'s entries on the disk: a rename in it kept through a power cut.
async fn sync_folder(folder: &Path) -> std::io::Result<()> {
    tokio::fs::File::open(folder).await?.sync_all().await
}

/// The file `name` taken away from `folder`, gone already or not.
///
/// # Errors
/// The file is there and can't be removed.
pub async fn forget(folder: &Path, name: &str) -> std::io::Result<()> {
    if !is_name(name) {
        return Ok(());
    }
    match tokio::fs::remove_file(folder.join(name)).await {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = Vec::new();
        DynamicImage::new_rgba8(width, height)
            .write_to(&mut Cursor::new(&mut bytes), image::ImageFormat::Png)
            .expect("a PNG");
        bytes
    }

    /// A picture turned upright by its EXIF, where no WASM turned it first:
    /// red left of blue, marked Orientation 6 (to be turned a quarter
    /// clockwise), is red over blue in the avatar.
    #[test]
    fn a_picture_is_turned_upright_by_its_exif() {
        use image::{ExtendedColorType, ImageEncoder, codecs::png::PngEncoder};

        let (width, height) = (40, 20);
        let sideways = image::RgbImage::from_fn(width, height, |x, _| {
            if x < width / 2 {
                image::Rgb([255, 0, 0])
            } else {
                image::Rgb([0, 0, 255])
            }
        });
        // A TIFF header, one entry: Orientation (0x0112), a SHORT, 6.
        let exif = vec![
            0x49, 0x49, 0x2a, 0, 8, 0, 0, 0, 1, 0, 0x12, 0x01, 3, 0, 1, 0, 0, 0, 6, 0, 0, 0, 0, 0,
            0, 0,
        ];
        let mut bytes = Vec::new();
        let mut encoder = PngEncoder::new(&mut bytes);
        encoder.set_exif_metadata(exif).expect("EXIF in a PNG");
        encoder
            .write_image(sideways.as_raw(), width, height, ExtendedColorType::Rgb8)
            .expect("a PNG");

        let made = image::load_from_memory(&avatar(&bytes).expect("taken"))
            .expect("a picture")
            .to_rgb8();
        let side = made.width();
        let (top, bottom) = (
            made.get_pixel(side / 2, 2),
            made.get_pixel(side / 2, side - 3),
        );
        assert!(top[0] > 200 && top[2] < 60, "red on top: {top:?}");
        assert!(bottom[2] > 200 && bottom[0] < 60, "blue below: {bottom:?}");
    }

    #[test]
    fn a_picture_becomes_a_square_jpeg_at_the_avatars_side() {
        let jpeg = avatar(&png(800, 600)).expect("taken");
        let made = image::load_from_memory(&jpeg).expect("a picture");
        assert_eq!((made.width(), made.height()), (AVATAR_SIDE, AVATAR_SIDE));
        assert_eq!(&jpeg[..3], &[0xFF, 0xD8, 0xFF], "a JPEG");
    }

    #[test]
    fn a_small_picture_is_never_enlarged() {
        let jpeg = avatar(&png(100, 120)).expect("taken");
        let made = image::load_from_memory(&jpeg).expect("a picture");
        assert_eq!((made.width(), made.height()), (100, 100));
    }

    #[test]
    fn what_isnt_a_picture_or_is_too_large_is_refused() {
        assert_eq!(avatar(b"not a picture"), Err(NOT_A_PICTURE));
        assert_eq!(avatar(&png(MAX_SIDE + 1, 10)), Err(NOT_A_PICTURE));
    }

    /// A PNG's signature and header chunk alone, `side` square, RGBA at
    /// `bits` a channel: what the decoder reads before a pixel.
    fn png_header(side: u32, bits: u8) -> Vec<u8> {
        let crc = |bytes: &[u8]| {
            let mut crc = 0xFFFF_FFFF_u32;
            for byte in bytes {
                crc ^= u32::from(*byte);
                for _ in 0..8 {
                    crc = if crc & 1 == 1 {
                        (crc >> 1) ^ 0xEDB8_8320
                    } else {
                        crc >> 1
                    };
                }
            }
            !crc
        };
        let mut chunk = b"IHDR".to_vec();
        chunk.extend(side.to_be_bytes());
        chunk.extend(side.to_be_bytes());
        // Bit depth, RGBA, deflate, adaptive filters, no interlace.
        chunk.extend([bits, 6, 0, 0, 0]);
        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        png.extend(13_u32.to_be_bytes());
        png.extend(&chunk);
        png.extend(crc(&chunk).to_be_bytes());
        // An empty image data chunk: the decoder reads the header up to it.
        png.extend(0_u32.to_be_bytes());
        png.extend(b"IDAT");
        png.extend(crc(b"IDAT").to_be_bytes());
        png
    }

    /// A 16-bit picture at the largest sides takes 288 MB decoded and is
    /// refused from its header; the same at 8 bits passes the check.
    #[test]
    fn a_sixteen_bit_picture_past_the_most_is_refused_before_its_pixels() {
        assert_eq!(avatar(&png_header(MAX_SIDE, 16)), Err(TOO_DEEP));
        // 8 bits: past the check, its missing pixels then unreadable.
        assert_eq!(avatar(&png_header(MAX_SIDE, 8)), Err(NOT_A_PICTURE));
    }

    /// An upload's place is given back with its bytes, once the work ends.
    #[tokio::test]
    async fn a_place_goes_with_its_bytes() {
        let place = Place::wait().await.expect("a place");
        assert_eq!(PLACES.available_permits(), AT_ONCE - 1);
        let made = make_avatar(place, png(10, 10)).await.expect("the task");
        assert!(made.is_ok(), "{made:?}");
        assert_eq!(PLACES.available_permits(), AT_ONCE);
    }

    /// A write that fails leaves nothing in the folder: here its rename,
    /// into a folder that isn't there, after the part was written.
    #[tokio::test]
    async fn a_failed_write_leaves_no_part() {
        let folder = std::env::temp_dir().join(format!("uploads-part-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder");
        let part = folder.join(".x.jpg.0.part");
        let written = write_whole(&part, &folder.join("missing/x.jpg"), b"jpeg").await;
        let left = part.exists();
        std::fs::remove_dir_all(&folder).expect("the folder taken away");
        assert!(written.is_err(), "the rename refused");
        assert!(!left, "the part left behind");
    }

    /// Saves take turns, and one runs to its end once the request waiting
    /// for it is gone.
    #[tokio::test]
    async fn saves_take_turns_and_finish_without_their_request() {
        use std::{
            sync::{
                Arc,
                atomic::{AtomicUsize, Ordering},
            },
            time::Duration,
        };
        let (now, most, done) = (
            Arc::new(AtomicUsize::new(0)),
            Arc::new(AtomicUsize::new(0)),
            Arc::new(AtomicUsize::new(0)),
        );
        let asked: Vec<_> = (0..3)
            .map(|_| {
                let (now, most, done) = (Arc::clone(&now), Arc::clone(&most), Arc::clone(&done));
                tokio::spawn(in_turn(async move {
                    let running = now.fetch_add(1, Ordering::SeqCst) + 1;
                    most.fetch_max(running, Ordering::SeqCst);
                    tokio::time::sleep(Duration::from_millis(20)).await;
                    now.fetch_sub(1, Ordering::SeqCst);
                    done.fetch_add(1, Ordering::SeqCst);
                }))
            })
            .collect();
        tokio::time::sleep(Duration::from_millis(5)).await;
        for request in &asked {
            request.abort();
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
        assert_eq!(most.load(Ordering::SeqCst), 1, "two saves at once");
        assert_eq!(
            done.load(Ordering::SeqCst),
            3,
            "a save given up with its request"
        );
    }

    /// The refusals name the limits they say.
    #[test]
    fn the_refusals_name_the_limits() {
        assert!(TOO_LARGE.contains(&format!("{} MB", MAX_BYTES / 1_000_000)));
        assert!(NOT_A_PICTURE.contains(&format!("{MAX_SIDE} pixels")));
    }

    #[test]
    fn a_name_is_the_hash_and_nothing_else() {
        let name = name_of(b"x");
        assert!(is_name(&name), "{name}");
        for wrong in ["../secret.jpg", "abc.jpg", &name.replace(".jpg", ".png")] {
            assert!(!is_name(wrong), "{wrong}");
        }
    }
}
