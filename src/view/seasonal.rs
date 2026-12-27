use super::{settings, Palette};
// Light and dark roles use the same ordering as the built-in palettes.
pub(super) fn colors(style: u32, night: bool) -> Option<&'static Palette> {
    static TET: [Palette; 2] = [
        Palette::new([
            0xfff7ef, 0xfffdf8, 0x45211d, 0x81483e, 0xf1cfc0, 0xb02332, 0xffffff, 0xffe0d6,
            0xfbece1, 0x901828,
        ]),
        Palette::new([
            0x30141d, 0x401c25, 0xfff1de, 0xe3b4a4, 0x663444, 0xff9390, 0x48101c, 0x702e3c,
            0x51232f, 0xff7477,
        ]),
    ];
    static BLOSSOM: [Palette; 2] = [
        Palette::new([
            0xfaf6fd, 0xfffcff, 0x372a48, 0x705779, 0xe5d6ec, 0x81419b, 0xffffff, 0xefdaf6,
            0xf4ebf9, 0x69317e,
        ]),
        Palette::new([
            0x261c34, 0x352644, 0xfceeff, 0xd4b6dd, 0x59436a, 0xe4abf5, 0x3b1745, 0x5a356a,
            0x442d54, 0xd28de7,
        ]),
    ];
    static SEA: [Palette; 2] = [
        Palette::new([
            0xf0f9fc, 0xfcffff, 0x0f344a, 0x376475, 0xc4e1ea, 0x006c95, 0xffffff, 0xc8eff7,
            0xe2f3f8, 0x005978,
        ]),
        Palette::new([
            0x0c2538, 0x10334b, 0xe4f9ff, 0x9ac9de, 0x285269, 0x60dbf4, 0x092d40, 0x174f69,
            0x163f59, 0x4ac3e7,
        ]),
    ];
    static AUTUMN: [Palette; 2] = [
        Palette::new([
            0xfff8e9, 0xfffdf5, 0x462c16, 0x775637, 0xe8d6b6, 0x95500b, 0xffffff, 0xffe6b9,
            0xfaefd9, 0x783609,
        ]),
        Palette::new([
            0x2b2119, 0x392b1d, 0xfff3de, 0xe2c39c, 0x59452b, 0xffc765, 0x43270e, 0x60401d,
            0x493721, 0xf3a63c,
        ]),
    ];
    static MOON: [Palette; 2] = [
        Palette::new([
            0xf6f6ff, 0xfdfcff, 0x26274f, 0x585a87, 0xd9d9f4, 0x5244b3, 0xffffff, 0xe5defe,
            0xeeeefe, 0x413594,
        ]),
        Palette::new([
            0x161932, 0x20264c, 0xf4f2ff, 0xb9bfec, 0x414773, 0xb4acff, 0x221b51, 0x403975,
            0x302e5b, 0x9c92f4,
        ]),
    ];
    static NOEL: [Palette; 2] = [
        Palette::new([
            0xf3faf8, 0xfbffff, 0x123938, 0x426664, 0xcbe5e0, 0x00695f, 0xffffff, 0xc9efe5,
            0xe2f4ed, 0x00584e,
        ]),
        Palette::new([
            0x0d242b, 0x123339, 0xe8faf7, 0xa7d1cf, 0x2c5359, 0x70e3cf, 0x072f2a, 0x18534f,
            0x1b4044, 0x53c8b7,
        ]),
    ];
    let pair = match style {
        settings::TET => &TET,
        settings::BLOSSOM => &BLOSSOM,
        settings::SEA => &SEA,
        settings::AUTUMN => &AUTUMN,
        settings::MOON => &MOON,
        settings::NOEL => &NOEL,
        _ => return None,
    };
    Some(&pair[night as usize])
}
