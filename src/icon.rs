//! Simge: üst üste iki tuş. Öndeki (son basılan) dolu.

pub fn rgba(size: u32, on: bool) -> Vec<u8> {
    let (back, front) = if on {
        ([0x9C, 0x2C, 0x6B], [0x24, 0x55, 0xC9])
    } else {
        ([0xA9, 0xB3, 0xBA], [0x7B, 0x87, 0x90])
    };
    // Köşesi yuvarlak karenin içinde mi (0..1 koordinat).
    let inside = |x: f32, y: f32, x0: f32, y0: f32, w: f32, r: f32| {
        let dx = (x0 + r - x).max(x - (x0 + w - r)).max(0.0);
        let dy = (y0 + r - y).max(y - (y0 + w - r)).max(0.0);
        dx * dx + dy * dy <= r * r
    };
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    const N: u32 = 4;
    for py in 0..size {
        for px in 0..size {
            let (mut c, mut a) = ([0u32; 3], 0u32);
            for i in 0..N * N {
                let x = (px as f32 + ((i % N) as f32 + 0.5) / N as f32) / size as f32;
                let y = (py as f32 + ((i / N) as f32 + 0.5) / N as f32) / size as f32;
                let hit = if inside(x, y, 0.36, 0.36, 0.60, 0.14) {
                    Some(front)
                } else if inside(x, y, 0.29, 0.29, 0.74, 0.18) {
                    None // iki tuş arasındaki boşluk
                } else if inside(x, y, 0.04, 0.04, 0.60, 0.14) {
                    Some(back)
                } else {
                    None
                };
                if let Some(h) = hit {
                    a += 1;
                    (0..3).for_each(|j| c[j] += h[j] as u32);
                }
            }
            c.iter().for_each(|v| out.push((v / a.max(1)) as u8));
            out.push((a * 255 / (N * N)) as u8);
        }
    }
    out
}
