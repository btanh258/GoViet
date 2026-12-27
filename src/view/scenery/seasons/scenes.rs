use super::*;

// Continue all background layers past the widest banner's left edge.
// A shape ending inside the fade leaves a vertical line in the hills.
const LEFT: f32 = -385.;

impl Brush<'_> {
    pub(super) fn scene(&mut self, style: u32, n: bool, paper: Option<u32>) {
        let (day, night, mid, far, deep, gold, sx) = match style {
            settings::TET => (
                0xffbd95, 0x732235, 0xbd3940, 0xe87550, 0x792637, 0xffe484, 220.,
            ),
            settings::MOON => (
                0xb8acee, 0x483887, 0x6354bb, 0xa083cc, 0x373171, 0xffdf86, 227.,
            ),
            settings::BLOSSOM => (
                0xe9bde3, 0x523461, 0x895499, 0xc68cc0, 0x66355e, 0xfff4df, 199.,
            ),
            settings::SEA => (
                0x9fe4ef, 0x125478, 0x137b9c, 0x58c7c6, 0x075680, 0xfff0a3, 218.,
            ),
            settings::AUTUMN => (
                0xffd180, 0x71422a, 0xbb5725, 0xe59034, 0x713422, 0xffd76b, 210.,
            ),
            _ => (
                0x9adcd8, 0x17575d, 0x17736c, 0x5bb1a9, 0x104b4c, 0xffdc82, 210.,
            ),
        };
        let sy = if style == settings::MOON { 50. } else { 47. };
        let len = self.art.width * (self.art.bottom - self.art.top) as usize;
        let sky = if n { night } else { day };
        self.art.pixels[..len].fill(sky);
        self.glow(if n { gold } else { 0xfff8dd }, sx, sy, 93.);
        if let Some(base) = paper {
            // Blend only the sky and sun halo. Flowers and stars stay sharp.
            let fade = self.art.scale * 43.;
            for y in self.art.top..self.art.bottom.min(fade.ceil() as i32) {
                let t = y as f32 / fade;
                let start = (y - self.art.top) as usize * self.art.width;
                for pixel in &mut self.art.pixels[start..start + self.art.width] {
                    *pixel = blend(base, *pixel, 0.80 + 0.20 * t * t * (3. - 2. * t));
                }
            }
        }
        let sun = if n { 0xfff1bd } else { 0xfff5cd };
        self.dot(sun, sx, sy, if style == settings::MOON { 34. } else { 24. });
        if style == settings::MOON {
            for (x, y, r) in [(213., 42., 6.), (240., 58., 9.), (234., 64., 5.)] {
                self.dot(blend(sun, 0xffdf9c, 0.46), x, y, r);
            }
        }
        if n || matches!(style, settings::MOON | settings::NOEL) {
            for j in 0..36 {
                let y = (j * 47 % 90) as f32;
                if !self.visible(y - 5., y + 5.) {
                    continue;
                }
                let mut b = self.at((j * 61 % 415) as f32, y, 0.16 + (j % 4) as f32 * 0.08, 0.);
                if j % 5 == 0 {
                    b.sparkle(0xfff9da);
                } else {
                    b.dot(0xfff8d7, 0., 0., 2.);
                }
            }
        }
        if style != settings::NOEL {
            for (x, y, k) in [
                (94., 28., 0.6),
                (170., 51., 0.72),
                (259., 35., 0.84),
                (331., 61., 0.96),
            ] {
                self.at(x, y, k, 0.).tint(
                    0xfffbf3,
                    &[
                        (-41., 0.),
                        (47., 0.),
                        (38., -3.),
                        (29., -3.),
                        (23., -9.),
                        (17., -10.),
                        (11., -9.),
                        (5., -16.),
                        (-1., -18.),
                        (-7., -16.),
                        (-13., -9.),
                        (-19., -10.),
                        (-24., -8.),
                        (-28., -4.),
                        (-36., -3.),
                    ],
                    if n { 0.14 } else { 0.56 },
                );
            }
        }
        self.tint(
            if n { deep } else { far },
            &[
                (LEFT, 57.),
                (-67., 76.),
                (-40., 70.),
                (0., 85.),
                (45., 72.),
                (95., 65.),
                (130., 66.),
                (153., 72.),
                (188., 58.),
                (228., 76.),
                (270., 45.),
                (298., 65.),
                (371., 20.),
                (431., 64.),
                (431., 118.),
                (LEFT, 118.),
            ],
            0.65,
        );
        self.tint(
            mid,
            &[
                (LEFT, 87.),
                (-61., 95.),
                (-35., 90.),
                (0., 111.),
                (124., 63.),
                (165., 86.),
                (210., 73.),
                (254., 93.),
                (339., 55.),
                (405., 83.),
                (435., 63.),
                (435., 118.),
                (LEFT, 118.),
            ],
            0.73,
        );
        match style {
            settings::TET => self.tet(n, deep),
            settings::MOON => self.moon(n, deep, gold),
            settings::BLOSSOM => self.blossom(deep),
            settings::SEA => self.sea(deep),
            settings::AUTUMN => self.autumn(n, deep),
            _ => self.noel(n, deep, gold),
        }
        if !matches!(style, settings::MOON | settings::NOEL) {
            for j in 0..3 {
                self.at(150. + j as f32 * 11., 36. - (j % 2) as f32 * 9., 0.59, 10.)
                    .bird(deep);
            }
        }
        for j in 0..9 {
            let y = 16. + (j * 29 % 95) as f32;
            if !self.visible(y - 10., y + 10.) {
                continue;
            }
            let mut b = self.at(
                (j * 109 % 411) as f32,
                y,
                0.25 + (j % 3) as f32 * 0.12,
                (j * 67) as f32,
            );
            match style {
                settings::TET => b.oval(0xf35850, 0., 0., 4., 9.),
                settings::BLOSSOM => b.oval(0xefbbda, 0., 0., 4., 9.),
                settings::AUTUMN => b.maple(0xffa821),
                _ => b.sparkle(gold),
            }
        }
    }

    fn tet(&mut self, n: bool, deep: u32) {
        self.at(169., 32., 0.78, 0.)
            .burst(if n { 0xffdf7b } else { 0xfffbe3 });
        self.at(268., 38., 0.9, 0.).burst(0xfff2ad);
        self.path(
            deep,
            &[
                (LEFT, 102.),
                (-53., 90.),
                (0., 112.),
                (51., 97.),
                (104., 90.),
                (170., 90.),
                (235., 97.),
                (300., 102.),
                (363., 98.),
                (430., 85.),
                (430., 120.),
                (LEFT, 120.),
            ],
        );
        for j in 0..4 {
            self.at(110. + 42. * j as f32, 103. - (j % 2) as f32 * 5., 0.71, 0.)
                .hut(deep, false);
        }
        self.at(0., 11., 1., 0.).twigs(settings::TET, deep);
        self.line(deep, 1.3, (330., 19.), (330., 41.));
        self.line(deep, 1.3, (390., 12.), (390., 28.));
        self.at(330., 53., 0.98, 0.).lantern(0xd52621);
        self.at(390., 40., 1.22, 0.).lantern(0xd52621);
        if self.visible(60., 120.) {
            self.at(276., 91., 1.15, -22.).lucky();
            self.at(295., 87., 1.18, 10.).lucky();
            self.at(339., 90., 1.34, -7.).cake();
            self.at(372., 96., 1.07, 12.).cake();
        }
        if self.visible(90., 120.) {
            for j in 0..7 {
                self.at(
                    298. + 18. * j as f32,
                    109. - (j * 19 % 10) as f32,
                    0.41 + (j % 3) as f32 * 0.14,
                    (j * 33) as f32,
                )
                .flower(0xffba32, 0xe05325);
            }
        }
    }

    fn moon(&mut self, n: bool, deep: u32, gold: u32) {
        for j in 0..6 {
            self.at(
                115. + 56. * j as f32,
                109. - (j % 2) as f32 * 4.,
                0.77 + (j % 3) as f32 * 0.14,
                0.,
            )
            .hut(deep, false);
        }
        let mut gate = self.at(265., 109., 1., 0.);
        gate.rect(deep, -19., -50., 38., 50.);
        gate.rect(0xfb6b38, -12., -51., 24., 44.);
        for j in 0..3 {
            let mut b = gate.at(0., -16. * j as f32, 1. - 0.18 * j as f32, 0.);
            b.path(
                deep,
                &[
                    (-39., -28.),
                    (-22., -26.),
                    (-11., -29.),
                    (0., -39.),
                    (11., -29.),
                    (22., -26.),
                    (39., -28.),
                    (34., -21.),
                    (26., -19.),
                    (-26., -19.),
                    (-34., -21.),
                ],
            );
            for d in [-1., 1.] {
                b.curve(gold, 1.5, (0., -39.), (15. * d, -22.), (39. * d, -28.));
            }
            b.rect(gold, -12., -18., 24., 3.);
        }
        gate.line(deep, 1.6, (0., -69.), (0., -81.));
        gate.dot(gold, 0., -81., 2.);
        gate.oval(gold, 0., -7., 8., 7.);
        gate.rect(gold, -8., -7., 16., 8.);
        self.curve(deep, 1.3, (110., 7.), (305., 86.), (432., 1.));
        for (x, y, d, k) in [
            (167., 26., 12., 0.62),
            (301., 39., 20., 0.725),
            (333., 33., 13., 0.83),
            (372., 23., 26., 0.935),
            (405., 12., 15., 1.04),
        ] {
            self.line(deep, 1., (x, y), (x, y + d));
            let mut light = self.at(x, y + d + 12., k, 0.);
            if n {
                light.glow(gold, 0., 0., 27.);
            }
            light.lantern(0xe54423);
        }
        let mut rabbit = self.at(348., 108., 0.73, 0.);
        rabbit.oval(0xfff9e5, -6., -29., 5., 17.);
        rabbit.at(8., -26., 1., 18.).oval(0xf8e3c6, 0., 0., 5., 17.);
        rabbit.dot(0xfff6e3, 0., -15., 13.);
        rabbit.oval(0xffeccb, 1., -2., 14., 12.);
        rabbit.dot(deep, -8., -17., 1.9);
        rabbit.dot(0xffb9a9, -9., -13., 2.6);
        rabbit.dot(0xfffbef, 14., -1., 5.);
    }

    fn drift(&mut self, c: u32, a: Point, b: Point, d: Point, e: Point) {
        let control = (2. * d.0 - b.0, 2. * d.1 - b.1);
        let mut pts = [(0., 0.); 36];
        pts[0] = (LEFT, a.1 - 9.);
        for i in 0..=16 {
            pts[i + 1] = quad(a, b, d, i as f32 / 16.);
            pts[i + 17] = quad(d, control, e, i as f32 / 16.);
        }
        pts[34] = (420., 120.);
        pts[35] = (LEFT, 120.);
        self.path(c, &pts);
    }
    fn noel(&mut self, n: bool, deep: u32, gold: u32) {
        for j in 0..13 {
            self.at(
                100. + 26. * j as f32,
                94. - (j * 7 % 15) as f32,
                0.47 + (j % 4) as f32 * 0.19,
                0.,
            )
            .pine(deep);
        }
        self.drift(
            if n { 0x74acc0 } else { 0xdaeff6 },
            (0., 113.),
            (100., 74.),
            (229., 93.),
            (420., 78.),
        );
        for (x, y, k) in [(216., 99., 0.78), (273., 97., 1.12), (309., 98., 0.64)] {
            self.at(x, y, k, 0.).hut(deep, true);
        }
        self.drift(
            if n { 0xa4d2df } else { 0xf7ffff },
            (0., 101.),
            (117., 86.),
            (248., 105.),
            (420., 89.),
        );
        self.at(365., 108., 1.78, 0.).pine(deep);
        for j in 0..12 {
            self.dot(
                [gold, 0xef544b, 0xf3fbf7][j % 3],
                365. + ((j * 13 % 29) as f32 - 14.) * (0.3 + j as f32 / 13.),
                43. + j as f32 * 5.,
                2.5,
            );
        }
        self.glow(gold, 365., 38., 15.);
        self.at(365., 38., 0.95, 0.).sparkle(gold);
        for j in 0..4 {
            self.at(
                287. + 33. * j as f32,
                23. + (j * 13 % 32) as f32,
                0.43 + j as f32 * 0.04,
                10.,
            )
            .flake(0xffffff);
        }
        for j in 0..3 {
            let x = 337. + 15. * j as f32;
            let y = 95. + (j % 2) as f32 * 6.;
            let (c, d) = if j % 2 == 1 {
                (gold, 0xef544b)
            } else {
                (0xef544b, gold)
            };
            self.rect(c, x, y, 13., 12.);
            self.rect(d, x + 5., y, 3., 12.);
        }
    }
    fn blossom(&mut self, deep: u32) {
        self.path(
            0x895499,
            &[
                (LEFT, 110.),
                (0., 116.),
                (70., 96.),
                (135., 86.),
                (202., 82.),
                (254., 87.),
                (331., 71.),
                (422., 63.),
                (422., 120.),
                (LEFT, 120.),
            ],
        );
        for i in 0..6 {
            let j = i as f32;
            let c = if i % 2 == 0 { 0xffe7e1 } else { 0xeab9d7 };
            let (a, b, d, e, f) = (
                (-5., 120. + 4. * j),
                (55., 115. + 5. * j),
                (115., 99. + 5. * j),
                (170., 76. + 6. * j),
                (262., 89. + 5. * j),
            );
            self.curve(c, 2., a, b, d);
            self.curve(c, 2., d, e, f);
            self.curve(
                c,
                2.,
                f,
                (2. * f.0 - e.0, 2. * f.1 - e.1),
                (441., 68. + 6. * j),
            );
        }
        self.at(264., 86., 0.84, 0.).hut(deep, false);
        self.at(222., 91., 0.6, 0.).hut(deep, false);
        self.at(0., 16., 1., 0.).twigs(settings::BLOSSOM, deep);
    }
    fn sea(&mut self, deep: u32) {
        self.rect(0x137b9c, LEFT, 77., 420. - LEFT, 43.);
        for j in 0..47 {
            self.rect(
                if j % 3 == 0 { 0xfff9c3 } else { 0x96efde },
                (j * 71 % 415) as f32,
                (79 + j * 11 % 40) as f32,
                (j * 13 % 31 + 4) as f32,
                1.7,
            );
        }
        self.path(
            0xffde9b,
            &[
                (420., 73.),
                (391., 81.),
                (349., 85.),
                (305., 85.),
                (284., 87.),
                (276., 93.),
                (282., 96.),
                (278., 100.),
                (250., 105.),
                (182., 118.),
                (420., 118.),
            ],
        );
        self.at(211., 87., 1., 0.).boat(deep);
        self.at(145., 82., 0.6, 0.).boat(deep);
        let mut t = self.at(330., 89., 0.845, 0.);
        t.rect(0xfff6e4, -8., -42., 16., 42.);
        t.rect(0xff9259, -8., -28., 16., 9.);
        t.rect(0xff9259, -8., -8., 16., 8.);
        t.rect(deep, -10., -45., 20., 4.);
        t.rect(0xfff0a3, -7., -55., 14., 10.);
        t.path(0xff9259, &[(-12., -55.), (12., -55.), (0., -64.)]);
        t.rect(deep, -4., -35., 4., 5.);
        let mut palm = self.at(391., 110., 1., 0.);
        palm.path(
            deep,
            &[
                (-3., 0.),
                (-9., -17.),
                (-10., -31.),
                (-8., -46.),
                (-4., -60.),
                (0., -60.),
                (-4., -33.),
                (-1., -18.),
                (6., 0.),
            ],
        );
        for j in 0..7 {
            palm.at(-1., -57., 1., j as f32 * 48.).path(
                if j % 2 == 0 { 0x24b4b5 } else { deep },
                &[
                    (0., 0.),
                    (6., -9.),
                    (13., -15.),
                    (21., -18.),
                    (30., -17.),
                    (38., -13.),
                    (44., -8.),
                    (32., -10.),
                    (22., -7.),
                    (23., -12.),
                ],
            );
        }
    }
    fn autumn(&mut self, n: bool, deep: u32) {
        self.rect(
            if n { 0x743520 } else { 0xf5b654 },
            LEFT,
            80.,
            420. - LEFT,
            40.,
        );
        for j in 0..48 {
            self.rect(
                0xffd76b,
                (j * 37 % 410) as f32,
                (82 + j * 11 % 34) as f32,
                (3 + j * 11 % 19) as f32,
                1.,
            );
        }
        let mut b = self.at(232., 94., 1., 0.);
        let mut arch = [(0., 0.); 34];
        for i in 0..=16 {
            let x = i as f32 * 9. - 72.;
            let t = 1. - (x / 72.).powi(2);
            arch[i] = (x, -18.5 * t);
            arch[33 - i] = (x, 7. - 17. * t);
        }
        b.path(deep, &arch);
        b.curve(0xcb4222, 3., (-72., -6.), (0., -43.), (72., -6.));
        for j in 0..13 {
            let x = -72. + 12. * j as f32;
            b.rect(0xb3391c, x, -8. - 18. * (1. - (x / 72.).powi(2)), 2.3, 11.);
        }
        self.path(
            deep,
            &[
                (244., 115.),
                (298., 94.),
                (354., 88.),
                (396., 83.),
                (428., 66.),
                (428., 120.),
                (244., 120.),
            ],
        );
        for j in 0..6 {
            let mut tree = self.at(
                295. + 24. * j as f32,
                98. - (j % 3) as f32 * 6.,
                0.6 + (j % 3) as f32 * 0.14,
                0.,
            );
            tree.line(deep, 3., (0., 3.), (0., -50.));
            tree.line(deep, 3., (0., -15.), (-14., -30.));
            tree.line(deep, 3., (0., -23.), (12., -37.));
            for i in 0..10 {
                tree.dot(
                    [0xffa821, 0xe2541f, 0xe68223][j % 3],
                    (i * 17 % 37) as f32 - 18.,
                    -36. - (i * 23 % 26) as f32,
                    12. + (i % 4) as f32,
                );
            }
        }
        self.at(0., 11., 1., 0.).twigs(settings::AUTUMN, deep);
    }
}
