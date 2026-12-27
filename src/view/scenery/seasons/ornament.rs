use super::*;
impl Brush<'_> {
    pub(super) fn bouquet(&mut self, style: u32, n: bool) {
        let (far, deep) = match style {
            settings::TET => (0xe87550, 0x792637),
            settings::BLOSSOM => (0xc68cc0, 0x66355e),
            settings::SEA => (0x58c7c6, 0x075680),
            settings::AUTUMN => (0xe59034, 0x713422),
            settings::MOON => (0xa083cc, 0x373171),
            _ => (0x5bb1a9, 0x104b4c),
        };
        if self.visible(100., 170.) {
            let c = blend(self.art.pixels[0], far, 0.47);
            for i in 0..7 {
                let j = i as f32;
                let (a, b, d) = (
                    (0., 128. + j * 4.),
                    (48., 92. + j * 7.),
                    (100., 129. + j * 4.),
                );
                self.curve(c, 0.8, a, b, d);
                self.curve(
                    c,
                    0.8,
                    d,
                    (2. * d.0 - b.0, 2. * d.1 - b.1),
                    (194., 124. + j * 4.),
                );
            }
        }
        match style {
            settings::TET => {
                self.at(56., 56., 1.1, 0.).burst(0xffc146);
                self.at(132., 31., 0.79, 0.).burst(0xf35850);
                if self.visible(50., 150.) {
                    self.at(79., 99., 1.7, -18.).lucky();
                    self.at(110., 92., 1.65, 9.).lucky();
                    self.at(122., 114., 1.56, 9.).cake();
                }
                if self.visible(105., 150.) {
                    for j in 0..9 {
                        self.at(
                            28. + j as f32 * 15.,
                            134. - (j * 11 % 16) as f32,
                            0.42 + (j % 3) as f32 * 0.19,
                            j as f32 * 29.,
                        )
                        .flower(0xffba32, 0xe05325);
                    }
                }
            }
            settings::MOON => {
                let cord = if n { 0xd5cced } else { 0x554d84 };
                self.curve(cord, 1., (-8., 47.), (76., 94.), (193., 20.));
                for (x, y, t, k) in [
                    (37., 102., 60., 1.55),
                    (84., 94., 60., 1.1),
                    (131., 83., 50., 1.35),
                ] {
                    self.line(cord, 1., (x, t), (x, t + 20.));
                    self.at(x, y, k, 0.).lantern(0xd64428);
                }
                for j in 0..7 {
                    self.at(
                        14. + 25. * j as f32,
                        53. - (j * 17 % 44) as f32,
                        0.33 + (j % 3) as f32 * 0.18,
                        0.,
                    )
                    .sparkle(0xed9140);
                }
            }
            settings::BLOSSOM | settings::AUTUMN => {
                self.curve(deep, 3., (-4., 161.), (42., 122.), (69., 62.));
                self.curve(deep, 3., (24., 133.), (59., 104.), (106., 112.));
                self.curve(deep, 3., (46., 106.), (42., 85.), (29., 69.));
                for j in 0..16 {
                    let y = 38. + (j * 53 % 94) as f32;
                    if self.visible(y - 20., y + 20.) {
                        let mut b = self.at(
                            16. + (j * 31 % 104) as f32,
                            y,
                            0.42 + (j % 4) as f32 * 0.22,
                            j as f32 * 43.,
                        );
                        if style == settings::AUTUMN {
                            b.maple([0xffa821, 0xe2541f, far][j % 3]);
                        } else {
                            b.flower(0xf6b6da, 0xbb4d9d);
                        }
                    }
                }
            }
            settings::SEA => {
                self.dot(0xffc35b, 110., 80., 32.);
                self.at(80., 103., 2.8, 0.)
                    .boat(if n { 0x8cdcff } else { 0x006a93 });
                for j in 0..4 {
                    self.at(44. + 23. * j as f32, 39. + (j * 11 % 23) as f32, 0.8, 0.)
                        .bird(0x137b9c);
                }
            }
            _ => {
                self.at(32., 117., 1.25, 0.).pine(0x17736c);
                self.at(69., 121., 1.91, 0.).pine(deep);
                self.at(103., 124., 1.05, 0.).pine(0x17736c);
                for j in 0..9 {
                    let y = 12. + (j * 29 % 95) as f32;
                    if self.visible(y - 13., y + 13.) {
                        self.at(
                            11. + (j * 37 % 152) as f32,
                            y,
                            0.36 + (j % 3) as f32 * 0.28,
                            j as f32 * 7.,
                        )
                        .flake(far);
                    }
                }
                self.at(70., 36., 0.84, 0.).sparkle(0xf3af1a);
            }
        }
    }
}
