//! Pictures of the frames a UI script asks for (CLIENT.md 9: `shot NAME`, `--shots DIR`).
//!
//! The frame is the window's own: the surface's texture is copied to a buffer after the
//! frame's draw was submitted and before it is presented, so the file holds exactly what
//! the window showed, world and interface, and nothing has to guess when to grab the
//! display. The file is a PNG whose pixels are stored, not packed (no codec is linked for
//! it): 6 MB for a 1920 x 1080 frame; whoever keeps many packs them
//! (`scripts/dev/stage.sh` does).

use std::path::Path;

use crate::Error;
use crate::render::Gpu;

/// A frame on its way out of the GPU: the copy was submitted, the bytes are not read yet.
pub struct Grab {
    buffer: wgpu::Buffer,
    width: u32,
    height: u32,
    bytes_per_row: u32,
    /// The surface keeps blue first (`Bgra8Unorm*`): the file wants red first.
    blue_first: bool,
}

/// Whether a surface of this format can be written as a picture: four bytes a pixel.
pub fn readable(format: wgpu::TextureFormat) -> bool {
    use wgpu::TextureFormat as F;
    matches!(
        format,
        F::Bgra8Unorm | F::Bgra8UnormSrgb | F::Rgba8Unorm | F::Rgba8UnormSrgb
    )
}

/// Copy the frame's texture to a buffer: after the frame's passes were submitted, before
/// the frame is presented (a presented texture is the window system's).
pub fn grab(gpu: &Gpu, texture: &wgpu::Texture) -> Grab {
    let (width, height) = (texture.width(), texture.height());
    let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    let bytes_per_row = (width * 4).div_ceil(align) * align;
    let buffer = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("shot"),
        size: (bytes_per_row * height) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = gpu
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("shot"),
        });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    gpu.queue.submit([encoder.finish()]);
    Grab {
        buffer,
        width,
        height,
        bytes_per_row,
        blue_first: matches!(
            texture.format(),
            wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
        ),
    }
}

impl Grab {
    /// Wait for the bytes and write them as a PNG (beside the file, then renamed: a
    /// reader never finds half a picture).
    pub fn write(self, gpu: &Gpu, path: &Path) -> Result<(), Error> {
        let (tx, rx) = std::sync::mpsc::channel();
        self.buffer.map_async(wgpu::MapMode::Read, .., move |r| {
            let _ = tx.send(r);
        });
        gpu.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|e| format!("poll: {e}"))?;
        rx.recv()??;
        let (width, height, rgb) = self.rgb()?;
        save(path, width, height, &rgb)?;
        Ok(())
    }

    /// The pixels, red first, once the buffer is mapped; the buffer is let go of.
    fn rgb(self) -> Result<(u32, u32, Vec<u8>), String> {
        let (w, h) = (self.width as usize, self.height as usize);
        let mut rgb = Vec::with_capacity(w * h * 3);
        {
            let data = self
                .buffer
                .get_mapped_range(..)
                .map_err(|e| format!("map range: {e}"))?;
            for row in data.chunks(self.bytes_per_row as usize).take(h) {
                for px in row[..w * 4].chunks_exact(4) {
                    if self.blue_first {
                        rgb.extend_from_slice(&[px[2], px[1], px[0]]);
                    } else {
                        rgb.extend_from_slice(&px[..3]);
                    }
                }
            }
        }
        self.buffer.unmap();
        Ok((self.width, self.height, rgb))
    }
}

/// A picture written beside its name and renamed.
fn save(path: &Path, width: u32, height: u32, rgb: &[u8]) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let part = path.with_extension("png.part");
    std::fs::write(&part, png(width, height, rgb))
        .map_err(|e| format!("{}: {e}", part.display()))?;
    std::fs::rename(&part, path).map_err(|e| format!("{}: {e}", path.display()))
}

/// The most bytes a burst keeps on the GPU until it is written (CLIENT.md 9.1): 1 GiB, 129
/// frames of 1920x1080 at four bytes a pixel (a row of 7,680 bytes).
pub const BURST_MOST_BYTES: u64 = 1 << 30;

/// The bytes `n` frames of `width` x `height` keep while a burst lasts (`grab`'s buffers).
pub fn burst_bytes(n: u32, width: u32, height: u32) -> u64 {
    let align = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
    let row = (width * 4).div_ceil(align) * align;
    n as u64 * row as u64 * height as u64
}

/// What the table beside a burst says of one of its frames (CLIENT.md 9.1).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Row {
    /// The frames presented before this one: the number the sound's trace gives too.
    pub frame: u64,
    /// When the frame began, in seconds since the client started.
    pub secs: f64,
    /// The tick the other bodies were drawn at (a double: a single has no room for its
    /// part of a tick once the zone is hours old), and the own body's predicted tick.
    pub render_tick: Option<f64>,
    pub predicted_tick: Option<u32>,
    /// Where the frame's sound begins in the dumped WAV (`--sound-dump`), in samples.
    pub wav_sample: Option<u64>,
    /// Models the frame asked for that were not on the GPU yet: a burst does not wait.
    pub pending: usize,
}

/// A burst (`shots N NAME`, CLIENT.md 9.1): N frames in a row as the window presented
/// them. Each is copied out of the GPU as it is made (`grab`) and left there until the
/// last; nothing is read back or written while it lasts, so that its frames come at the
/// pace they would have come at. `T` is what is kept of a frame (a `Grab`; nothing in a
/// test).
pub struct Burst<T = Grab> {
    pub name: String,
    want: usize,
    kept: Vec<(Row, T)>,
}

/// A burst asked for: its frames being kept, or written.
pub enum Taking {
    Keeping(Burst),
    Writing(Writing),
}

impl<T> Burst<T> {
    pub fn new(name: String, want: u32) -> Burst<T> {
        Burst {
            name,
            want: want as usize,
            kept: Vec::with_capacity(want as usize),
        }
    }

    pub fn full(&self) -> bool {
        self.kept.len() >= self.want
    }

    /// A frame presented while the burst lasts.
    pub fn keep(&mut self, row: Row, frame: T) {
        if !self.full() {
            self.kept.push((row, frame));
        }
    }

    /// The pictures' names, in order: `NAME-01` and on, with as many digits as the number
    /// of frames has, two at least.
    pub fn names(&self) -> Vec<String> {
        let digits = self.want.to_string().len().max(2);
        (1..=self.kept.len())
            .map(|i| format!("{}-{i:0digits$}", self.name))
            .collect()
    }

    /// The table beside the pictures (`NAME.frames.tsv`): a line a frame, tabs between.
    pub fn table(&self) -> String {
        let rate = crate::sound::synth::RATE as f64;
        let or = |v: Option<String>| v.unwrap_or_else(|| "-".to_string());
        let mut out = String::from(
            "picture\tframe\trun_s\trender_tick\tpredicted_tick\twav_sample\twav_s\tmodels_pending\n",
        );
        for (name, (row, _)) in self.names().iter().zip(&self.kept) {
            out.push_str(&format!(
                "{name}\t{}\t{:.4}\t{}\t{}\t{}\t{}\t{}\n",
                row.frame,
                row.secs,
                or(row.render_tick.map(|t| format!("{t:.3}"))),
                or(row.predicted_tick.map(|t| t.to_string())),
                or(row.wav_sample.map(|s| s.to_string())),
                or(row.wav_sample.map(|s| format!("{:.6}", s as f64 / rate))),
                row.pending
            ));
        }
        out
    }
}

impl Burst<Grab> {
    /// The burst is over: its frames are read back (the GPU waited for once, here) and
    /// written with the table on a thread of their own, so that the frames after it go
    /// on; the script waits for `Writing::done`.
    pub fn write(self, gpu: &Gpu, dir: &Path) -> Result<Writing, Error> {
        let names = self.names();
        let table = self.table();
        let (tx, rx) = std::sync::mpsc::channel();
        for (_, grab) in &self.kept {
            let tx = tx.clone();
            grab.buffer.map_async(wgpu::MapMode::Read, .., move |r| {
                let _ = tx.send(r);
            });
        }
        drop(tx);
        gpu.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|e| format!("poll: {e}"))?;
        for _ in &self.kept {
            rx.recv()
                .map_err(|_| "a frame of the burst was not read back")??;
        }
        let dir = dir.to_path_buf();
        let frames: Vec<Grab> = self.kept.into_iter().map(|(_, g)| g).collect();
        let (done, rx) = std::sync::mpsc::channel();
        std::thread::Builder::new()
            .name("burst".into())
            .spawn(move || {
                let written = (|| {
                    for (grab, name) in frames.into_iter().zip(&names) {
                        let (w, h, rgb) = grab.rgb()?;
                        save(&dir.join(format!("{name}.png")), w, h, &rgb)?;
                    }
                    let path = dir.join(format!("{}.frames.tsv", self.name));
                    std::fs::write(&path, table).map_err(|e| format!("{}: {e}", path.display()))?;
                    Ok(names)
                })();
                let _ = done.send(written);
            })?;
        Ok(Writing { rx })
    }
}

/// A burst's pictures on their way to the disk.
pub struct Writing {
    rx: std::sync::mpsc::Receiver<Result<Vec<String>, String>>,
}

impl Writing {
    /// The pictures' names once all are written; an error is one that could not be.
    pub fn done(&self) -> Option<Result<Vec<String>, String>> {
        match self.rx.try_recv() {
            Ok(written) => Some(written),
            Err(std::sync::mpsc::TryRecvError::Empty) => None,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                Some(Err("the burst's writer ended without a word".into()))
            }
        }
    }
}

/// A PNG of `width` x `height` pixels of three bytes each (red, green, blue), stored.
pub fn png(width: u32, height: u32, rgb: &[u8]) -> Vec<u8> {
    let row = width as usize * 3;
    // The picture's bytes as the format wants them: every row after a zero (no filter).
    let mut raw = Vec::with_capacity((row + 1) * height as usize);
    for line in rgb.chunks(row.max(1)).take(height as usize) {
        raw.push(0);
        raw.extend_from_slice(line);
    }
    // A zlib stream of stored blocks (65,535 bytes at most each), and the sum of what it holds.
    let mut data = Vec::with_capacity(raw.len() + raw.len() / 65535 * 5 + 16);
    data.extend_from_slice(&[0x78, 0x01]);
    let mut blocks = raw.chunks(65535).peekable();
    if blocks.peek().is_none() {
        data.extend_from_slice(&[1, 0, 0, 0xff, 0xff]);
    }
    while let Some(block) = blocks.next() {
        let len = block.len() as u16;
        data.push(u8::from(blocks.peek().is_none()));
        data.extend_from_slice(&len.to_le_bytes());
        data.extend_from_slice(&(!len).to_le_bytes());
        data.extend_from_slice(block);
    }
    data.extend_from_slice(&adler32(&raw).to_be_bytes());

    let mut out = Vec::with_capacity(data.len() + 64);
    out.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    let mut header = Vec::with_capacity(13);
    header.extend_from_slice(&width.to_be_bytes());
    header.extend_from_slice(&height.to_be_bytes());
    // Eight bits a channel, true colour, the one compression and filter method, no interlace.
    header.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &header);
    chunk(&mut out, b"IDAT", &data);
    chunk(&mut out, b"IEND", &[]);
    out
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let from = out.len();
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let sum = crc32(&out[from..]);
    out.extend_from_slice(&sum.to_be_bytes());
}

fn adler32(bytes: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    // 5552 bytes are the most that cannot overflow before the remainder is taken.
    for part in bytes.chunks(5552) {
        for &byte in part {
            a += byte as u32;
            b += a;
        }
        a %= 65521;
        b %= 65521;
    }
    (b << 16) | a
}

fn crc32(bytes: &[u8]) -> u32 {
    // A nibble at a time: sixteen words of table, fast enough for a frame.
    const TABLE: [u32; 16] = [
        0x0000_0000,
        0x1db7_1064,
        0x3b6e_20c8,
        0x26d9_30ac,
        0x76dc_4190,
        0x6b6b_51f4,
        0x4db2_6158,
        0x5005_713c,
        0xedb8_8320,
        0xf00f_9344,
        0xd6d6_a3e8,
        0xcb61_b38c,
        0x9b64_c2b0,
        0x86d3_d2d4,
        0xa00a_e278,
        0xbdbd_f21c,
    ];
    let mut crc = !0u32;
    for &byte in bytes {
        crc ^= byte as u32;
        crc = (crc >> 4) ^ TABLE[(crc & 15) as usize];
        crc = (crc >> 4) ^ TABLE[(crc & 15) as usize];
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sums_are_the_formats_own() {
        // The check values of the two sums (zlib's and PNG's specifications).
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
        assert_eq!(crc32(b"IEND"), 0xae42_6082);
        assert_eq!(adler32(b"Wikipedia"), 0x11e6_0398);
        assert_eq!(adler32(&[]), 1);
        // Long enough to need the remainder taken on the way.
        assert_eq!(adler32(&vec![0xff; 100_000]), {
            let (mut a, mut b) = (1u64, 0u64);
            for _ in 0..100_000 {
                a = (a + 0xff) % 65521;
                b = (b + a) % 65521;
            }
            ((b << 16) | a) as u32
        });
    }

    /// The picture's bytes read back out of the file as a decoder would: the chunks in
    /// order with their sums, the stored blocks joined, the rows unfiltered.
    fn unpack(file: &[u8]) -> (u32, u32, Vec<u8>) {
        assert_eq!(&file[..8], b"\x89PNG\r\n\x1a\n");
        let mut at = 8;
        let mut chunks = Vec::new();
        while at < file.len() {
            let len = u32::from_be_bytes(file[at..at + 4].try_into().unwrap()) as usize;
            let body = &file[at + 4..at + 8 + len];
            let sum = u32::from_be_bytes(file[at + 8 + len..at + 12 + len].try_into().unwrap());
            assert_eq!(crc32(body), sum, "a chunk's sum");
            chunks.push((&body[..4], &body[4..]));
            at += 12 + len;
        }
        let kinds: Vec<&[u8]> = chunks.iter().map(|c| c.0).collect();
        assert_eq!(kinds, [&b"IHDR"[..], b"IDAT", b"IEND"]);
        let header = chunks[0].1;
        let width = u32::from_be_bytes(header[..4].try_into().unwrap());
        let height = u32::from_be_bytes(header[4..8].try_into().unwrap());
        assert_eq!(&header[8..], [8, 2, 0, 0, 0]);
        let data = chunks[1].1;
        assert_eq!(&data[..2], [0x78, 0x01]);
        let (mut at, mut raw) = (2, Vec::new());
        loop {
            let last = data[at] == 1;
            let len = u16::from_le_bytes([data[at + 1], data[at + 2]]);
            assert_eq!(!len, u16::from_le_bytes([data[at + 3], data[at + 4]]));
            raw.extend_from_slice(&data[at + 5..at + 5 + len as usize]);
            at += 5 + len as usize;
            if last {
                break;
            }
        }
        assert_eq!(data[at..], adler32(&raw).to_be_bytes());
        let row = width as usize * 3 + 1;
        let mut rgb = Vec::new();
        for line in raw.chunks(row) {
            assert_eq!(line[0], 0, "no filter");
            rgb.extend_from_slice(&line[1..]);
        }
        (width, height, rgb)
    }

    #[test]
    fn a_picture_is_a_png_any_decoder_reads() {
        // Larger than one stored block (65,535 bytes), and none at all.
        for (w, h) in [(300u32, 200u32), (1, 1), (0, 0)] {
            let rgb: Vec<u8> = (0..w * h * 3).map(|i| (i * 7 % 251) as u8).collect();
            let file = png(w, h, &rgb);
            assert_eq!(unpack(&file), (w, h, rgb));
        }
    }

    /// CLIENT.md 9.1: a burst keeps the frames given it, no more, names them in order and
    /// says of each its number, its time, its ticks and where its sound is.
    #[test]
    fn a_burst_keeps_its_frames_names_them_and_tables_them() {
        let mut b: Burst<()> = Burst::new("fb".into(), 3);
        for frame in 40..45 {
            b.keep(
                Row {
                    frame,
                    secs: frame as f64 / 60.0,
                    render_tick: Some(frame as f64 * 0.5),
                    predicted_tick: Some(frame as u32 + 7),
                    wav_sample: (frame != 41).then_some(frame * 735),
                    pending: 0,
                },
                (),
            );
        }
        assert!(b.full());
        assert_eq!(b.names(), ["fb-01", "fb-02", "fb-03"]);
        let table = b.table();
        let lines: Vec<&str> = table.lines().collect();
        assert_eq!(lines.len(), 4, "{table}");
        assert!(lines[0].starts_with("picture\tframe\trun_s"));
        assert_eq!(
            lines[1],
            "fb-01\t40\t0.6667\t20.000\t47\t29400\t1.333333\t0"
        );
        assert_eq!(lines[2], "fb-02\t41\t0.6833\t20.500\t48\t-\t-\t0");
        let long: Burst<()> = Burst::new("x".into(), 120);
        assert_eq!(long.names().len(), 0);
        let mut long = long;
        long.keep(Row::default(), ());
        assert_eq!(long.names(), ["x-001"]);
        // The render tick keeps its part of a tick however old the zone is (2^24 ticks:
        // 72.8 hours at 64 Hz, where a single holds only every second whole tick).
        let old = Row {
            render_tick: Some(16_777_217.181),
            ..Row::default()
        };
        let mut days: Burst<()> = Burst::new("d".into(), 1);
        days.keep(old, ());
        assert!(
            days.table().contains("\t16777217.181\t"),
            "{}",
            days.table()
        );
        // What a burst keeps on the GPU: a row of 1920 pixels is 7,680 bytes, already
        // aligned; 120 frames of 1920x1080 fit the cap, 120 of 3840x2160 do not.
        assert_eq!(burst_bytes(1, 1920, 1080), 8_294_400);
        assert!(burst_bytes(120, 1920, 1080) <= BURST_MOST_BYTES);
        assert!(burst_bytes(120, 3840, 2160) > BURST_MOST_BYTES);
        assert_eq!(burst_bytes(1, 1, 1), 256, "a row is aligned to 256 bytes");
    }
}
