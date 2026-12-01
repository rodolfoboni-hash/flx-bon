//! Procedural provisional FLX Bon icon, shared by the window and the Windows resource.

pub fn pixels() -> Vec<u8> {
    const SIZE: u32 = 64;
    const F: [u8; 7] = [31, 16, 16, 30, 16, 16, 16];
    const B: [u8; 7] = [30, 17, 17, 30, 17, 17, 30];
    let mut rgba = vec![0; (SIZE * SIZE * 4) as usize];
    for y in 0..SIZE {
        for x in 0..SIZE {
            let idx = ((y * SIZE + x) * 4) as usize;
            let inside = (7..57).contains(&x) && (7..57).contains(&y);
            let glyph = if (12..32).contains(&x) { Some((&F, x - 12)) } else if (34..54).contains(&x) { Some((&B, x - 34)) } else { None };
            let ink = glyph.is_some_and(|(rows, dx)| (18..46).contains(&y) && rows[((y - 18) / 4) as usize] & (1 << (4 - dx / 4)) != 0);
            let color = if ink { [255, 255, 255, 255] } else if inside { [25, 96, 190, 255] } else { [0, 0, 0, 0] };
            rgba[idx..idx + 4].copy_from_slice(&color);
        }
    }
    rgba
}
