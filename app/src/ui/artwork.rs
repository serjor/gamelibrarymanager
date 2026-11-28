//! The covers: asked for one time, decoded off the thread of the window, and
//! kept for as long as they are in use.
//!
//! A library has thousands of covers and a window shows forty. Thus a cover is
//! loaded when a screen first draws it, kept small, and dropped again — the
//! pixels and the texture — when the memory that the covers can use is full
//! and nobody drew it for the longest time.
//!
//! The file as the store sent it stays in the cache folder of the system, so
//! that the next start draws the wall with no request.

use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::Arc;

use gpui::{App, Global, RenderImage};
use image::Frame;

use crate::state::SERVICE;
use crate::ui::backend::Backend;

/// The hosts that a cover can come from: IGDB, and the stores that give a
/// header with the copy. An address of any other host is not asked for — the
/// address comes from data, and data must not make the application call a
/// server that it does not know.
const HOSTS: [&str; 2] = ["images.igdb.com", "cdn.cloudflare.steamstatic.com"];
/// GOG serves its images from numbered hosts of this domain.
const GOG_SUFFIX: &str = ".gog-statics.com";

/// A file larger than this is not a cover.
const MAX_FILE_BYTES: usize = 8 * 1024 * 1024;
/// The widest that a cover is kept. The wall shows it at less than half of
/// this, and the record at about this.
const MAX_WIDTH: u32 = 520;
/// How much memory the decoded covers can use, all together.
const MAX_DECODED_BYTES: usize = 160 * 1024 * 1024;
/// How many requests run at the same time.
const PARALLEL: usize = 6;

/// What a screen gets when it asks for a cover.
#[derive(Clone)]
pub enum Art {
    /// The request is in progress. The screen draws the placeholder.
    Loading,
    Ready(Arc<RenderImage>),
    /// There is no image at that address, or it is not an image. The screen
    /// draws the pattern of a record with no art.
    Failed,
}

enum Entry {
    Loading,
    Ready {
        image: Arc<RenderImage>,
        bytes: usize,
        used: u64,
    },
    Failed,
}

/// The covers in memory.
pub struct ArtStore {
    entries: HashMap<String, Entry>,
    decoded_bytes: usize,
    clock: u64,
    http: reqwest::Client,
    limit: Arc<tokio::sync::Semaphore>,
    cache_dir: Option<PathBuf>,
}

impl Global for ArtStore {}

impl ArtStore {
    pub fn new() -> Self {
        let cache_dir = dirs::cache_dir().map(|dir| dir.join(SERVICE).join("covers"));
        if let Some(dir) = &cache_dir {
            let _ = std::fs::create_dir_all(dir);
        }
        Self {
            entries: HashMap::new(),
            decoded_bytes: 0,
            clock: 0,
            http: crate::state::http_client(),
            limit: Arc::new(tokio::sync::Semaphore::new(PARALLEL)),
            cache_dir,
        }
    }
}

impl Default for ArtStore {
    fn default() -> Self {
        Self::new()
    }
}

/// Says if a cover can be asked for at this address.
pub fn is_cover_host(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    // A host with a user or a port is not one of ours.
    if host.contains(['@', ':']) {
        return false;
    }
    HOSTS.contains(&host)
        || host
            .strip_suffix(GOG_SUFFIX)
            .is_some_and(|name| !name.is_empty() && !name.contains('.'))
}

/// The name of the file that keeps a cover in the cache folder.
fn cache_name(url: &str) -> String {
    let mut hasher = DefaultHasher::new();
    url.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// The cover at an address. The first call starts the request and gives
/// [`Art::Loading`]; the window draws again when the cover is there.
pub fn art(url: &str, cx: &mut App) -> Art {
    if !cx.has_global::<ArtStore>() {
        return Art::Failed;
    }
    let store = cx.global_mut::<ArtStore>();
    store.clock += 1;
    let now = store.clock;
    match store.entries.get_mut(url) {
        Some(Entry::Loading) => return Art::Loading,
        Some(Entry::Failed) => return Art::Failed,
        Some(Entry::Ready { image, used, .. }) => {
            *used = now;
            return Art::Ready(image.clone());
        }
        None => {}
    }
    if !is_cover_host(url) {
        store.entries.insert(url.to_owned(), Entry::Failed);
        return Art::Failed;
    }
    store.entries.insert(url.to_owned(), Entry::Loading);

    let http = store.http.clone();
    let limit = store.limit.clone();
    let file = store
        .cache_dir
        .as_ref()
        .map(|dir| dir.join(cache_name(url)));
    let address = url.to_owned();
    let task = Backend::runtime(cx).spawn(async move {
        let _permit = limit.acquire_owned().await.ok()?;
        let bytes = fetch(&http, &address, file).await?;
        // The decode is work for a processor, not a wait: it does not go on
        // the threads that serve the requests.
        tokio::task::spawn_blocking(move || decode(&bytes))
            .await
            .ok()?
    });

    let address = url.to_owned();
    cx.spawn(async move |cx| {
        let decoded = task.await.ok().flatten();
        let _ = cx.update(|cx| {
            finish(&address, decoded, cx);
            cx.refresh_windows();
        });
    })
    .detach();
    Art::Loading
}

/// The file from the cache folder, or from the store, which then goes to the
/// cache folder.
async fn fetch(http: &reqwest::Client, url: &str, file: Option<PathBuf>) -> Option<Vec<u8>> {
    if let Some(file) = &file
        && let Ok(bytes) = tokio::fs::read(file).await
    {
        return Some(bytes);
    }
    let response = http.get(url).send().await.ok()?.error_for_status().ok()?;
    let bytes = response.bytes().await.ok()?;
    if bytes.is_empty() || bytes.len() > MAX_FILE_BYTES {
        return None;
    }
    if let Some(file) = &file {
        let _ = tokio::fs::write(file, &bytes).await;
    }
    Some(bytes.to_vec())
}

/// Decodes a file into the pixels that GPUI draws, not wider than
/// [`MAX_WIDTH`].
fn decode(bytes: &[u8]) -> Option<(RenderImage, usize)> {
    let image = image::load_from_memory(bytes).ok()?;
    let image = if image.width() > MAX_WIDTH {
        image.thumbnail(MAX_WIDTH, u32::MAX)
    } else {
        image
    };
    let mut pixels = image.into_rgba8();
    // GPUI wants blue first.
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let size = pixels.as_raw().len();
    Some((RenderImage::new(vec![Frame::new(pixels)]), size))
}

/// Keeps the result of a request, and makes space if the covers use too much.
fn finish(url: &str, decoded: Option<(RenderImage, usize)>, cx: &mut App) {
    let mut dropped = Vec::new();
    {
        let store = cx.global_mut::<ArtStore>();
        store.clock += 1;
        let entry = match decoded {
            Some((image, bytes)) => {
                store.decoded_bytes += bytes;
                Entry::Ready {
                    image: Arc::new(image),
                    bytes,
                    used: store.clock,
                }
            }
            None => Entry::Failed,
        };
        store.entries.insert(url.to_owned(), entry);

        while store.decoded_bytes > MAX_DECODED_BYTES {
            // The cover that nobody drew for the longest time goes. A screen
            // that draws it again asks for it again, from the cache folder.
            let oldest = store
                .entries
                .iter()
                .filter_map(|(key, entry)| match entry {
                    Entry::Ready { used, .. } => Some((*used, key.clone())),
                    _ => None,
                })
                .min();
            let Some((_, key)) = oldest else { break };
            if let Some(Entry::Ready { image, bytes, .. }) = store.entries.remove(&key) {
                store.decoded_bytes -= bytes;
                dropped.push(image);
            }
        }
    }
    // The texture goes with the pixels: without this, the memory of the
    // graphics card grows with each cover that the library ever showed.
    for image in dropped {
        cx.drop_image(image, None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cover_comes_only_from_igdb_and_from_the_stores() {
        assert!(is_cover_host(
            "https://images.igdb.com/igdb/image/upload/t_cover_big/co1.jpg"
        ));
        assert!(is_cover_host(
            "https://cdn.cloudflare.steamstatic.com/steam/apps/620/header.jpg"
        ));
        assert!(is_cover_host("https://images-4.gog-statics.com/abc.jpg"));
    }

    #[test]
    fn an_address_of_another_host_is_not_asked_for() {
        assert!(!is_cover_host("https://example.com/cover.jpg"));
        assert!(!is_cover_host("http://images.igdb.com/cover.jpg"));
        assert!(!is_cover_host("https://images.igdb.com.example.com/a.jpg"));
        assert!(!is_cover_host("https://images.igdb.com@example.com/a.jpg"));
        assert!(!is_cover_host("https://.gog-statics.com/a.jpg"));
        assert!(!is_cover_host("https://a.b.gog-statics.com/a.jpg"));
        assert!(!is_cover_host("https://evilgog-statics.com/a.jpg"));
        assert!(!is_cover_host("file:///etc/passwd"));
    }

    #[test]
    fn a_file_that_is_not_an_image_gives_no_cover() {
        assert!(decode(b"<html>not found</html>").is_none());
        assert!(decode(&[]).is_none());
    }

    #[test]
    fn a_wide_cover_is_kept_small_and_with_blue_first() {
        let mut source = image::RgbaImage::new(1040, 520);
        for pixel in source.pixels_mut() {
            *pixel = image::Rgba([255, 0, 0, 255]);
        }
        let mut file = std::io::Cursor::new(Vec::new());
        source
            .write_to(&mut file, image::ImageFormat::Png)
            .expect("the test image encodes");

        let (image, bytes) = decode(file.get_ref()).expect("a PNG decodes");
        let size = image.size(0);
        assert_eq!((size.width.0, size.height.0), (520, 260));
        assert_eq!(bytes, 520 * 260 * 4);
        // Red in the file is the third byte of the pixel that GPUI gets.
        assert_eq!(
            &image.as_bytes(0).expect("one frame")[..4],
            &[0, 0, 255, 255]
        );
    }
}
