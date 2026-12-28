//! Shared 32-unit paths for the tray, settings and quick actions.
//! At 96 DPI a 16 px icon uses a 1.5 px stroke with rounded ends.
use super::{blend, blit};
use crate::{assist, options, panels, CLEAR, COPY, EXIT, OPTIONS};
use windows_sys::Win32::Graphics::Gdi::HDC;

pub(crate) const CHECK: i32 = -1;
pub(super) const INFO: i32 = -2;
pub(super) const SEARCH: i32 = -3;
pub(super) const DOWN: i32 = -4;
const CIRCLE: &[u8] = &[
    16, 2, 21, 3, 26, 6, 29, 11, 30, 16, 29, 21, 26, 26, 21, 29, 16, 30, 11, 29, 6, 26, 3, 21, 2,
    16, 3, 11, 6, 6, 11, 3, 16, 2,
];

fn paths(command: i32) -> &'static [&'static [u8]] {
    match command {
        INFO => &[CIRCLE, &[16, 14, 16, 23], &[16, 8, 16, 9]],
        SEARCH => &[
            &[
                13, 4, 17, 5, 20, 8, 22, 13, 21, 17, 18, 20, 13, 22, 9, 21, 6, 18, 4, 13, 5, 9, 8,
                6, 13, 4,
            ],
            &[20, 20, 29, 29],
        ],
        DOWN => &[&[6, 12, 16, 22, 26, 12]],
        COPY => &[
            &[10, 10, 27, 10, 27, 29, 10, 29, 10, 10],
            &[5, 22, 3, 22, 3, 3, 20, 3, 20, 5],
        ],
        CLEAR => &[
            &[4, 8, 28, 8],
            &[12, 8, 12, 4, 20, 4, 20, 8],
            &[8, 8, 9, 28, 23, 28, 24, 8],
            &[13, 13, 13, 23],
            &[19, 13, 19, 23],
        ],
        options::LIGHT => &[
            &[
                16, 9, 21, 11, 23, 16, 21, 21, 16, 23, 11, 21, 9, 16, 11, 11, 16, 9,
            ],
            &[16, 2, 16, 5],
            &[16, 27, 16, 30],
            &[2, 16, 5, 16],
            &[27, 16, 30, 16],
            &[6, 6, 8, 8],
            &[24, 24, 26, 26],
            &[6, 26, 8, 24],
            &[24, 8, 26, 6],
        ],
        options::DARK => &[&[
            11, 3, 6, 6, 3, 11, 2, 16, 3, 21, 6, 26, 11, 29, 16, 30, 21, 29, 26, 26, 29, 21, 22,
            21, 17, 19, 13, 15, 11, 10, 11, 3,
        ]],
        panels::APPEARANCE => &[
            &[
                15, 29, 10, 28, 6, 25, 3, 20, 2, 15, 3, 10, 6, 6, 11, 3, 16, 2, 22, 3, 27, 7, 30,
                13, 30, 17, 28, 21, 24, 22, 20, 21, 17, 22, 17, 25, 18, 27, 17, 29, 15, 29,
            ],
            &[9, 15, 10, 15],
            &[14, 9, 15, 9],
            &[21, 10, 22, 10],
            &[24, 15, 25, 15],
        ],
        panels::INPUT => &[
            &[4, 6, 28, 6, 30, 8, 30, 24, 28, 26, 4, 26, 2, 24, 2, 8, 4, 6],
            &[7, 11, 8, 11],
            &[13, 11, 14, 11],
            &[19, 11, 20, 11],
            &[25, 11, 26, 11],
            &[7, 16, 8, 16],
            &[13, 16, 14, 16],
            &[19, 16, 20, 16],
            &[25, 16, 26, 16],
            &[10, 21, 22, 21],
        ],
        panels::SYSTEM | options::SYSTEM_THEME => &[
            &[10, 28, 2, 28, 2, 4, 14, 4, 14, 8],
            &[6, 9, 8, 9],
            &[12, 11, 30, 11, 30, 23, 12, 23, 12, 11],
            &[21, 23, 21, 28],
            &[16, 28, 26, 28],
        ],
        panels::DATA => &[
            &[4, 3, 23, 3, 29, 9, 29, 28, 28, 29, 4, 29, 3, 28, 3, 4, 4, 3],
            &[9, 3, 9, 12, 21, 12, 21, 3],
            &[9, 29, 9, 18, 23, 18, 23, 29],
        ],
        CHECK => &[&[6, 16, 13, 23, 26, 9]],
        assist::ABBR => &[&[18, 2, 5, 18, 15, 18, 13, 30, 27, 13, 17, 13, 18, 2]],
        assist::JOINED => &[
            &[12, 14, 7, 19, 6, 22, 7, 25, 10, 27, 13, 27, 16, 25, 20, 21],
            &[12, 11, 17, 6, 20, 5, 23, 5, 26, 8, 26, 12, 24, 15, 20, 19],
            &[11, 21, 21, 11],
        ],
        assist::ACCENTS => &[
            &[3, 28, 12, 9, 21, 28],
            &[7, 21, 17, 21],
            &[12, 5, 17, 2],
            &[25, 7, 25, 15],
            &[21, 11, 29, 11],
        ],
        assist::SPELL => &[
            &[3, 18, 8, 5, 13, 18],
            &[5, 14, 11, 14],
            &[17, 13, 21, 17, 29, 7],
            &[3, 26, 7, 24, 11, 26, 15, 24, 19, 26, 23, 24, 27, 26],
        ],
        assist::CAPS => &[
            &[2, 24, 8, 8, 14, 24],
            &[4, 19, 12, 19],
            &[29, 13, 29, 24],
            &[
                29, 16, 26, 13, 22, 13, 19, 15, 18, 19, 19, 22, 22, 24, 26, 24, 29, 21,
            ],
        ],
        OPTIONS => &[
            &[
                13, 3, 19, 3, 20, 7, 23, 8, 27, 7, 30, 12, 27, 15, 27, 18, 30, 21, 27, 26, 23, 25,
                20, 26, 19, 30, 13, 30, 12, 26, 9, 25, 5, 26, 2, 21, 5, 18, 5, 15, 2, 12, 5, 7, 9,
                8, 12, 7, 13, 3,
            ],
            &[
                16, 11, 20, 13, 21, 16, 20, 20, 16, 22, 12, 20, 11, 16, 12, 13, 16, 11,
            ],
        ],
        options::UPDATE => &[
            &[5, 12, 9, 7, 14, 5, 19, 5, 24, 7, 27, 11],
            &[27, 5, 27, 12, 20, 12],
            &[27, 20, 23, 25, 18, 27, 13, 27, 8, 25, 5, 21],
            &[5, 27, 5, 20, 12, 20],
        ],
        EXIT => &[
            &[16, 2, 16, 15],
            &[
                9, 6, 6, 9, 4, 13, 4, 18, 6, 23, 10, 27, 16, 29, 22, 27, 26, 23, 28, 18, 28, 13,
                26, 9, 23, 6,
            ],
        ],
        _ => &[],
    }
}

// A stroke mask is independent of the theme, control state and animation.
// Cache only the active DPI sizes, with a fixed cap on retained entries.
#[derive(Default)]
struct Masks {
    entries: Vec<(i32, i32, Vec<u8>)>,
    pixels: Vec<u32>,
}

thread_local! {
    static MASKS: std::cell::RefCell<Masks> = std::cell::RefCell::new(Masks::default());
}

pub(super) fn discard() {
    MASKS.set(Masks::default());
}
fn coverage(id: i32, size: i32) -> Vec<u8> {
    // A bit per subpixel gives rounded joins a single coverage value even
    // where multiple strokes cross. No repeated alpha blending at vertices.
    const K: i32 = 8;
    let width = size * K;
    let scale = width as f32 / 32.;
    let r = scale * if id == CHECK { 1.9 } else { 1.5 };
    let map = |v: u8| v as f32 * scale - 0.5;
    let mut mask = vec![0u64; (size * size) as usize];
    for path in paths(id) {
        for segment in path.windows(4).step_by(2) {
            let (a, b) = (map(segment[0]), map(segment[1]));
            let (c, d) = (map(segment[2]), map(segment[3]));
            let (dx, dy) = (c - a, d - b);
            let inv = (dx * dx + dy * dy).recip();
            let range = |s: f32, t: f32| {
                ((s.min(t) - r).ceil() as i32).max(0)..=((s.max(t) + r) as i32).min(width - 1)
            };
            for j in range(b, d) {
                for i in range(a, c) {
                    let (u, v) = (i as f32 - a, j as f32 - b);
                    let t = ((u * dx + v * dy) * inv).clamp(0., 1.);
                    let (u, v) = (u - t * dx, v - t * dy);
                    if u * u + v * v <= r * r {
                        mask[(j / K * size + i / K) as usize] |= 1u64 << ((j % K) * K + i % K);
                    }
                }
            }
        }
    }
    mask.into_iter()
        .map(|bits| bits.count_ones() as u8)
        .collect()
}

pub(crate) unsafe fn draw(dc: HDC, id: i32, x: i32, y: i32, size: i32, ink: u32, bg: u32) {
    if size <= 0 {
        return;
    }
    let rgb = |c: u32| c.swap_bytes() >> 8;
    let (ink, bg) = (rgb(ink), rgb(bg));
    MASKS.with_borrow_mut(|cache| {
        let Masks { entries, pixels } = cache;
        let idx = entries
            .iter()
            .position(|(i, n, _)| (*i, *n) == (id, size))
            .unwrap_or_else(|| {
                if entries.len() >= 48 {
                    entries.clear();
                }
                entries.push((id, size, coverage(id, size)));
                entries.len() - 1
            });
        let mask = &entries[idx].2;
        pixels.clear();
        pixels.extend(mask.iter().map(|&c| blend(bg, ink, c as f32 / 64.)));
        blit(dc, x, y, size, size, pixels);
    });
}

#[test]
fn strokes_fit_the_icon_and_have_nonzero_length() {
    for id in crate::TRAY_COMMANDS[1..].iter().copied().chain([
        panels::APPEARANCE,
        panels::INPUT,
        panels::SYSTEM,
        panels::DATA,
        options::LIGHT,
        options::DARK,
        options::SYSTEM_THEME,
        CLEAR,
        COPY,
        SEARCH,
        DOWN,
        CHECK,
        INFO,
    ]) {
        assert!(!paths(id).is_empty(), "missing icon {id}");
        for path in paths(id) {
            assert!(path.len() >= 4 && path.len() % 2 == 0);
            assert!(path.iter().all(|n| (2..=30).contains(n)));
            for line in path.windows(4).step_by(2) {
                assert_ne!(&line[0..2], &line[2..4], "zero length in {id}");
            }
        }
    }
}
