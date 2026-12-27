use super::*;

impl Brush<'_> {
    pub(super) fn mark(&mut self, style: u32, n: bool) {
        match style {
            settings::AUTO_SEASON => self.four_seasons(n),
            settings::BLOSSOM => self.flower(0xf6b6da, 0xbb4d9d),
            settings::SEA => self.boat(if n { 0x8cdcff } else { 0x006a93 }),
            settings::AUTUMN => self.maple(0xf99a22),
            settings::TET => self.flower(0xffba32, 0xe05325),
            settings::MOON => self.lantern(0xdd4129),
            settings::NOEL => self.flake(if n { 0x70e3cf } else { 0x14716e }),
            _ => {}
        }
    }
    fn four_seasons(&mut self, night: bool) {
        // Four leaves, clockwise from spring. Keep the veins broad at menu size.
        let colors = if night {
            [0xff93c2, 0x59dfb0, 0xffac48, 0x74d4ff]
        } else {
            [0xec6094, 0x1eac7b, 0xf68a27, 0x349cd3]
        };
        for (i, color) in colors.into_iter().enumerate() {
            let mut leaf = self.at(0., 0., 1., i as f32 * 90.);
            leaf.path(
                color,
                &[
                    (-1., -1.),
                    (-5., -1.),
                    (-7.5, -1.4),
                    (-9.6, -2.5),
                    (-11.1, -4.4),
                    (-11.9, -7.),
                    (-12., -12.),
                    (-7., -11.9),
                    (-4.4, -11.1),
                    (-2.5, -9.6),
                    (-1.4, -7.5),
                    (-1., -5.),
                ],
            );
            leaf.tint(
                0xffffff,
                &[(-1., -1.), (-6., -4.5), (-9.5, -9.5), (-4.5, -6.)],
                0.5,
            );
        }
        self.dot(0xffc144, 0., 0., 2.5);
    }

    pub(super) fn sparkle(&mut self, c: u32) {
        self.path(
            c,
            &[
                (0., -9.),
                (1., -2.),
                (7., 0.),
                (1., 2.),
                (0., 9.),
                (-1., 2.),
                (-7., 0.),
                (-1., -2.),
            ],
        );
    }
    pub(super) fn flake(&mut self, c: u32) {
        for j in 0..6 {
            let mut b = self.at(0., 0., 1., j as f32 * 60.);
            b.line(c, 1.5, (0., 0.), (0., -12.));
            for x in [-3., 3.] {
                b.line(c, 1.5, (x, -9.), (0., -6.));
            }
        }
        self.dot(c, 0., 0., 2.);
    }
    pub(super) fn flower(&mut self, c: u32, vein: u32) {
        for j in 0..5 {
            let mut b = self.at(0., 0., 1., j as f32 * 72.);
            b.path(
                c,
                &[
                    (0., 1.),
                    (-4., -2.5),
                    (-6., -6.),
                    (-6., -9.),
                    (-5., -11.),
                    (-3., -12.),
                    (0., -11.),
                    (3., -12.5),
                    (5., -11.8),
                    (6., -9.),
                    (5., -5.),
                    (2., -1.),
                ],
            );
            b.tint(vein, &[(0., 0.), (-2., -8.), (1., -5.), (3., -8.)], 0.4);
        }
        self.dot(0xffa52e, 0., 0., 2.6);
        for (x, y) in [
            (0., -3.),
            (2.6, -1.5),
            (2.6, 1.5),
            (0., 3.),
            (-2.6, 1.5),
            (-2.6, -1.5),
        ] {
            self.dot(0xfff2aa, x, y, 1.);
        }
    }
    pub(super) fn lantern(&mut self, c: u32) {
        self.rect(0xeeb657, -1., 10., 2., 7.);
        self.path(c, &[(-2., 16.), (-3., 24.), (3., 24.), (2., 16.)]);
        for (w, fill) in [(13.5, c), (9.7, 0xff912e), (5.1, 0xffce64)] {
            self.oval(fill, 0., 0., w, 10.5);
        }
        self.line(0xfff1ab, 0.8, (0., -10.), (0., 10.));
        for d in [-1., 1.] {
            self.curve(0xfff1ab, 0.8, (5. * d, -10.), (14. * d, 0.), (5. * d, 10.));
        }
        self.rect(0x993c26, -5., -12., 10., 2.7);
        self.rect(0x9e3e2a, -5., 9.7, 10., 2.7);
        self.rect(0xffcf53, -4., 12., 8., 1.);
    }
    pub(super) fn pine(&mut self, c: u32) {
        if !self.visible(-40., 2.) {
            return;
        }
        self.rect(0x104b4c, -1.2, -30., 2.4, 32.);
        for j in 0..4 {
            let i = j as f32;
            let mut b = self.at(0., -8. * i, 1. - i * 0.13, 0.);
            b.path(c, &[(0., -22.), (-12., 0.), (0., -3.), (12., 0.)]);
            b.tint(
                0xe6faff,
                &[
                    (0., -23.),
                    (-9., -7.),
                    (-3., -11.),
                    (0., -8.),
                    (4., -12.),
                    (9., -7.),
                ],
                0.83,
            );
        }
    }
    pub(super) fn hut(&mut self, roof: u32, winter: bool) {
        if !self.visible(-40., 1.) {
            return;
        }
        let light = if winter { 0xd8f7ff } else { 0xffe484 };
        self.path(
            if winter { 0xa5453a } else { 0xd06a35 },
            &[
                (-24., 0.),
                (-24., -20.),
                (-9., -35.),
                (20., -35.),
                (20., 0.),
            ],
        );
        self.path(
            if winter { 0xda6950 } else { 0xffb84e },
            &[(-9., -36.), (4., -20.), (4., 0.), (-24., 0.), (-24., -20.)],
        );
        self.rect(roof, 10., -38., 5., 14.);
        self.path(
            roof,
            &[
                (-30., -19.),
                (-10., -38.),
                (12., -38.),
                (29., -17.),
                (3., -17.),
                (-10., -32.),
                (-24., -19.),
            ],
        );
        for (p, q) in [
            ((-30., -19.), (-10., -38.)),
            ((-10., -38.), (12., -38.)),
            ((12., -38.), (29., -17.)),
            ((-10., -38.), (6., -19.)),
        ] {
            self.line(light, if winter { 3. } else { 1.1 }, p, q);
        }
        self.rect(roof, -13., -14., 7., 14.);
        for x in [-21., 7., 14.] {
            self.rect(0xfff0a4, x, -14., 4., 7.);
        }
        self.dot(0xffe484, -10., -22., 2.3);
    }
    pub(super) fn cake(&mut self) {
        self.path(
            0x355f43,
            &[
                (-15., -11.),
                (-14., -14.),
                (-11., -15.),
                (11., -15.),
                (14., -14.),
                (15., -11.),
                (15., 11.),
                (14., 14.),
                (11., 15.),
                (-11., 15.),
                (-14., 14.),
                (-15., 11.),
            ],
        );
        self.rect(0x6f9351, -14., -14., 26., 26.);
        for x in [-13., -11.] {
            self.line(0x4e7c47, 1.5, (x, -12.), (11., -2. - x));
        }
        for d in [-6., 5.] {
            self.line(0xfff2aa, 1.8, (d, -15.), (d, 15.));
            self.line(0xfff2aa, 1.8, (-15., d), (15., d));
        }
    }
    pub(super) fn lucky(&mut self) {
        self.rect(0xcb3027, -11., -18., 22., 36.);
        self.path(
            0xff5925,
            &[
                (-11., -17.),
                (-6., -12.),
                (0., -10.5),
                (6., -12.),
                (11., -17.),
            ],
        );
        self.curve(0xffbe48, 1., (-10., -15.), (0., -5.), (10., -15.));
        self.at(0., 1., 0.54, 0.).flower(0xffba32, 0xe05325);
        self.line(0xffe484, 1., (-6., 13.), (6., 13.));
    }
    pub(super) fn burst(&mut self, c: u32) {
        if !self.visible(-30., 30.) {
            return;
        }
        for j in 0..15 {
            let mut b = self.at(0., 0., if j % 2 == 0 { 0.85 } else { 1.15 }, j as f32 * 24.);
            b.curve(c, 1.4, (0., -6.), (2., -11.), (0., -19.));
            b.dot(c, 0., -23., 1.3);
        }
    }
    pub(super) fn maple(&mut self, c: u32) {
        let pts = [
            (0., 9.),
            (-10., 10.),
            (-8., 7.),
            (-15., 2.),
            (-11., 2.),
            (-12., -4.),
            (-5., 0.),
            (-7., -10.),
            (-3., -8.),
            (0., -17.),
            (3., -8.),
            (7., -11.),
            (5., 0.),
            (13., -5.),
            (11., 1.),
            (15., 2.),
            (8., 7.),
            (10., 10.),
        ];
        self.path(c, &pts);
        self.tint(
            0xc24923,
            &[
                (0., 9.),
                (0., -17.),
                (3., -8.),
                (7., -11.),
                (5., 0.),
                (13., -5.),
                (11., 1.),
                (15., 2.),
                (8., 7.),
                (10., 10.),
            ],
            0.36,
        );
        self.line(0x93421c, 1.1, (0., 15.), (0., -8.));
        for x in [8., -8.] {
            self.line(0x93421c, 1., (0., 6.), (x, 1.));
        }
    }
    pub(super) fn boat(&mut self, c: u32) {
        self.path(
            c,
            &[
                (-18., 3.),
                (-11., 6.),
                (0., 6.),
                (19., 2.),
                (12., 9.),
                (-9., 9.),
            ],
        );
        self.line(0x075680, 1.3, (0., -19.), (0., 3.));
        self.path(0xfff7d2, &[(-2., -18.), (-13., 1.), (-2., 1.)]);
        self.path(0xff8a5a, &[(2., -12.), (12., 1.), (2., 1.)]);
        for (a, y, b) in [(-15., 13., -6.), (0., 11., 16.), (5., 15., 11.)] {
            self.line(0x58c7c6, 1., (a, y), (b, y));
        }
    }
    pub(super) fn twigs(&mut self, style: u32, deep: u32) {
        if !self.visible(-20., 66.) {
            return;
        }
        for (p, q, r) in [
            ((417., 0.), (363., 6.), (343., 26.)),
            ((343., 26.), (323., 46.), (285., 46.)),
            ((372., 8.), (352., 8.), (322., 3.)),
            ((372., 9.), (369., 29.), (391., 42.)),
            ((345., 25.), (309., 23.), (296., 11.)),
        ] {
            self.curve(deep, 3., p, q, r);
        }
        for j in 0..34 {
            let x = 291. + (j * 37 % 120) as f32;
            let y = (405. - x) * 0.25 + (j * 17 % 30) as f32 - 10.;
            if self.visible(y - 16., y + 16.) {
                let mut b = self.at(x, y, 0.26 + (j % 5) as f32 * 0.14, (j * 47) as f32);
                match style {
                    settings::AUTUMN => b.maple([0xe2541f, 0xffa821, 0xffd76b][j % 3]),
                    settings::BLOSSOM => b.flower([0xffe9f7, 0xefb5e0, 0xec95c2][j % 3], deep),
                    _ => b.flower([0xed4340, 0xf98054, 0xffbf41][j % 3], deep),
                }
            }
        }
    }
    pub(super) fn bird(&mut self, c: u32) {
        self.curve(c, 1.6, (-8., -2.), (-4., -3.), (0., 1.));
        self.curve(c, 1.6, (0., 1.), (4., -3.), (8., -2.));
    }
}
