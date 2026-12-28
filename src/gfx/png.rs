//! Pixels to a file anybody can open.

pub fn png(path: &str, w: u32, h: u32, rgba: &[u8]) -> std::io::Result<()> {
    if let Some(d) = std::path::Path::new(path).parent() {
        std::fs::create_dir_all(d)?;
    }
    let mut raw = Vec::with_capacity((w * 3 + 1) as usize * h as usize);
    for y in 0..h as usize {
        // each byte minus the one above it: that packs a lot better
        raw.push(if y > 0 { 2 } else { 0 });
        for x in 0..w as usize {
            for k in 0..3 {
                let i = (y * w as usize + x) * 4 + k;
                raw.push(if y > 0 { rgba[i].wrapping_sub(rgba[i - w as usize * 4]) } else { rgba[i] });
            }
        }
    }
    let table: [u32; 256] = std::array::from_fn(|i| (0..8).fold(i as u32, |c, _| if c & 1 > 0 { c >> 1 ^ 0xEDB88320 } else { c >> 1 }));
    let crc = |d: &[u8]| !d.iter().fold(!0u32, |c, b| table[((c ^ *b as u32) & 255) as usize] ^ c >> 8);
    let mut o: Vec<u8> = vec![0x89, b'P', b'N', b'G', 13, 10, 26, 10];
    let mut chunk = |k: &[u8; 4], d: &[u8]| {
        o.extend((d.len() as u32).to_be_bytes());
        let mut b = k.to_vec();
        b.extend(d);
        o.extend(&b);
        o.extend(crc(&b).to_be_bytes());
    };
    let mut head = vec![];
    head.extend(w.to_be_bytes());
    head.extend(h.to_be_bytes());
    head.extend([8, 2, 0, 0, 0]);
    chunk(b"IHDR", &head);
    chunk(b"IDAT", &miniz_oxide::deflate::compress_to_vec_zlib(&raw, 5));
    chunk(b"IEND", &[]);
    std::fs::write(path, o)
}
