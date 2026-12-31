//! assets/icon.ico üretir: cargo run --example make_icon
fn main() {
    let sizes = [16u32, 24, 32, 48, 64, 128];
    let (mut head, mut body) = (vec![0u8, 0, 1, 0, sizes.len() as u8, 0], vec![]);
    for s in sizes {
        let mut img: Vec<u8> = vec![];
        for v in [40, s, s * 2, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] {
            img.extend(v.to_le_bytes());
        }
        let px = easypeek::icon::rgba(s, true);
        for row in px.chunks((s * 4) as usize).rev() {
            row.chunks(4).for_each(|p| img.extend([p[2], p[1], p[0], p[3]]));
        }
        img.resize(img.len() + (s.div_ceil(32) * 4 * s) as usize, 0);
        head.extend([s as u8, s as u8, 0, 0, 1, 0, 32, 0]);
        head.extend((img.len() as u32).to_le_bytes());
        head.extend((6 + 16 * sizes.len() as u32 + body.len() as u32).to_le_bytes());
        body.extend(img);
    }
    head.extend(body);
    std::fs::write("assets/icon.ico", head).unwrap();
}
