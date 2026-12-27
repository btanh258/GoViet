use super::*;
impl Art {
    pub(super) fn season(&mut self, style: u32, night: bool) {
        match style {
            settings::TET => self.tet(night),
            settings::BLOSSOM => self.blossom(night),
            settings::SEA => self.sea(night),
            settings::AUTUMN => self.autumn(night),
            settings::MOON => self.moon(night),
            settings::NOEL => self.noel(night),
            _ => (),
        }
    }

    // Distances in 96-DPI editor units. The scan converter clips each band.
    fn line(&mut self, c: u32, (x, y): (i32, i32), (u, v): (i32, i32), weight: f32) {
        let (x, y, u, v) = (x as f32, y as f32, u as f32, v as f32);
        let d = ((u - x).powi(2) + (v - y).powi(2)).sqrt().max(0.01);
        let (dx, dy) = ((v - y) * weight / (2. * d), (x - u) * weight / (2. * d));
        self.fill_path(
            c,
            &[
                (x + dx, y + dy),
                (u + dx, v + dy),
                (u - dx, v - dy),
                (x - dx, y - dy),
            ],
        );
    }
    fn sky(&mut self, c: u32) {
        for y in self.top..self.bottom {
            let t = y as f32 / (self.scale * 120.);
            let i = (y - self.top) as usize * self.width;
            let color = blend(self.pixels[i], c, t * t);
            self.pixels[i..i + self.width].fill(color);
        }
    }
    fn sparkle(&mut self, c: u32, x: i32, y: i32, r: i32) {
        self.glow(c, x, y, r * 2, 0.24);
        let (x, y, r) = (x as i16, y as i16, r as i16);
        self.shape(
            c,
            &[
                (x, y - r),
                (x + 1, y - 1),
                (x + r, y),
                (x + 1, y + 1),
                (x, y + r),
                (x - 1, y + 1),
                (x - r, y),
                (x - 1, y - 1),
            ],
        );
    }
    fn flowers(&mut self, c: u32, center: u32, x: i32, y: i32, r: i32) {
        for (dx, dy) in [(0, -10), (-10, -3), (10, -3), (-6, 8), (6, 8)] {
            self.oval(c, x + dx * r / 10, y + dy * r / 10, r, r);
        }
        self.oval(center, x, y, (r + 1) / 2, (r + 1) / 2);
    }
    fn temple(&mut self, x: i16, y: i16, c: u32, light: u32) {
        for (i, w) in [13, 20, 28].into_iter().enumerate() {
            let y = y + i as i16 * 13;
            self.shape(
                c,
                &[
                    (x - w, y + 1),
                    (x - 7, y - 4),
                    (x, y - 10),
                    (x + 7, y - 4),
                    (x + w, y + 1),
                    (x + w + 4, y - 2),
                    (x + w, y + 5),
                    (x - w, y + 5),
                    (x - w - 4, y - 2),
                ],
            );
            self.rect(
                c,
                (x - w / 2) as i32,
                y as i32 + 4,
                (x + w / 2) as i32,
                y as i32 + 16,
            );
            for d in [-4, 0, 4] {
                self.rect(
                    light,
                    x as i32 + d - 1,
                    y as i32 + 6,
                    x as i32 + d + 1,
                    y as i32 + 10,
                );
            }
        }
    }
    fn tet(&mut self, n: bool) {
        self.sky(if n { 0x9f3137 } else { 0xffd6ad });
        let gold = if n { 0xffd77d } else { 0xe7911e };
        let ink = if n { 0x371426 } else { 0x97332b };
        for (x, y, k, c) in [
            (297, 64, 19, if n { 0xff998f } else { 0xe9735d }),
            (372, 40, 31, gold),
            (214, 80, 11, gold),
        ] {
            self.glow(c, x, y, k, 0.36);
            for j in 0..20 {
                let (a, b) = (j as f32 * std::f32::consts::PI / 10.).sin_cos();
                let r = if j % 2 == 0 { k } else { k * 2 / 3 };
                let pos = |f: f32| {
                    (
                        x + (r as f32 * a * f).round() as i32,
                        y + (r as f32 * b * f).round() as i32,
                    )
                };
                self.line(c, pos(0.36), pos(0.82), 1.);
                let (u, v) = pos(1.);
                self.oval(c, u, v, 1, 1);
            }
        }
        self.hill(
            if n { 0x903036 } else { 0xf7b174 },
            &[
                (0, 118),
                (125, 114),
                (172, 97),
                (241, 110),
                (320, 90),
                (369, 99),
                (442, 70),
                (511, 88),
                (556, 67),
                (556, 120),
                (0, 120),
            ],
        );
        self.temple(356, 79, ink, gold);
        self.hill(
            if n { 0x661c2c } else { 0xdc5550 },
            &[
                (0, 120),
                (128, 110),
                (240, 114),
                (312, 101),
                (354, 112),
                (415, 85),
                (510, 99),
                (556, 78),
                (556, 120),
            ],
        );
        self.hill(
            ink,
            &[
                (110, 120),
                (221, 108),
                (284, 115),
                (345, 103),
                (403, 112),
                (469, 89),
                (556, 107),
                (556, 120),
            ],
        );
        for (x, y) in [
            (185, 113),
            (232, 112),
            (302, 116),
            (370, 110),
            (414, 107),
            (463, 100),
            (536, 109),
        ] {
            self.glow(0xffdb76, x, y, 6, 0.55);
            self.oval(0xffe299, x, y, 1, 1);
        }
        self.shape(
            ink,
            &[
                (556, 3),
                (533, 16),
                (496, 23),
                (479, 33),
                (434, 31),
                (476, 37),
                (501, 28),
                (534, 23),
                (556, 16),
            ],
        );
        for (a, b) in [
            ((516, 23), (492, 9)),
            ((456, 34), (442, 17)),
            ((539, 17), (525, 47)),
            ((492, 29), (472, 52)),
        ] {
            self.line(ink, a, b, 2.);
        }
        for (x, y, r) in [
            (439, 18, 4),
            (455, 33, 5),
            (476, 51, 3),
            (493, 10, 4),
            (503, 24, 6),
            (527, 42, 5),
            (538, 18, 4),
            (545, 31, 3),
            (424, 34, 2),
        ] {
            self.flowers(
                if r % 2 == 0 { 0xffbf25 } else { 0xffdf58 },
                0xcb4924,
                x,
                y,
                r,
            );
        }
        for (x, y, r) in [(451, 38, 13), (519, 28, 18)] {
            let cy = y + r + 8;
            if n {
                self.glow(0xff8e24, x, cy, r + 13, 0.55);
            }
            self.rect(gold, x - 1, y, x + 1, cy + r + 13);
            self.rect(gold, x - 4, cy - r - 2, x + 4, cy + r + 2);
            self.ellipse(x, cy, r + 2, r, |t, _| {
                blend(if n { 0xffb843 } else { 0xf96129 }, 0xb4081a, t * t)
            });
            for d in [-1, 1] {
                self.line(0xffcf61, (x + d * 3, cy - r), (x + d * 7, cy), 0.9);
                self.line(0xffcf61, (x + d * 7, cy), (x + d * 3, cy + r), 0.9);
            }
            self.oval(0xffc648, x, cy + r + 5, 2, 2);
            self.rect(0xe83723, x - 2, cy + r + 7, x + 2, cy + r + 15);
        }
    }
    fn blossom(&mut self, n: bool) {
        self.sky(if n { 0x8d5d88 } else { 0xf7d6ed });
        if n {
            self.stars();
        }
        let c = if n {
            [0x745681, 0x563b70, 0x37274f, 0x261c38]
        } else {
            [0xddc9ee, 0xbba5d4, 0x856ba4, 0x604372]
        };
        self.glow(0xffdaea, 364, 53, 46, 0.4);
        self.oval(if n { 0xffe6c8 } else { 0xffb799 }, 364, 53, 22, 22);
        self.shape(
            c[0],
            &[
                (0, 118),
                (123, 102),
                (163, 88),
                (205, 93),
                (266, 54),
                (286, 70),
                (304, 62),
                (363, 94),
                (423, 57),
                (439, 63),
                (473, 39),
                (556, 83),
                (556, 120),
                (0, 120),
            ],
        );
        self.shape(
            c[1],
            &[
                (0, 120),
                (77, 106),
                (145, 113),
                (203, 86),
                (242, 97),
                (286, 72),
                (297, 78),
                (327, 66),
                (382, 96),
                (435, 71),
                (488, 85),
                (556, 40),
                (556, 120),
            ],
        );
        for (x, y, r) in [(212, 90, 48), (302, 101, 76), (403, 87, 57), (475, 77, 46)] {
            self.ellipse(x, y, r, 10, |t, b| blend(b, 0xffecfc, (1. - t) * 0.57));
        }
        self.hill(
            c[2],
            &[
                (37, 120),
                (135, 106),
                (193, 109),
                (240, 96),
                (292, 116),
                (338, 102),
                (423, 78),
                (461, 95),
                (556, 50),
                (556, 120),
            ],
        );
        self.hill(
            c[3],
            &[
                (184, 120),
                (266, 109),
                (317, 115),
                (406, 93),
                (449, 100),
                (503, 79),
                (556, 82),
                (556, 120),
            ],
        );
        for i in 0..3 {
            self.line(c[1], (350 + i * 21, 120), (426 + i * 29, 104 - i * 4), 1.5);
        }
        let branch = if n { 0x291a32 } else { 0x593047 };
        self.shape(
            branch,
            &[
                (556, 119),
                (530, 96),
                (512, 63),
                (471, 42),
                (444, 46),
                (399, 30),
                (446, 42),
                (470, 36),
                (501, 46),
                (477, 16),
                (514, 46),
                (537, 60),
                (556, 67),
            ],
        );
        for (a, b) in [
            ((452, 43), (436, 18)),
            ((486, 29), (511, 14)),
            ((530, 63), (537, 23)),
            ((523, 53), (467, 66)),
            ((443, 42), (411, 58)),
            ((425, 39), (414, 15)),
        ] {
            self.line(branch, a, b, 2.);
        }
        for (x, y, r) in [
            (395, 28, 3),
            (417, 22, 5),
            (430, 35, 4),
            (410, 56, 4),
            (440, 18, 4),
            (456, 38, 6),
            (467, 26, 3),
            (477, 43, 4),
            (480, 14, 4),
            (501, 23, 6),
            (515, 13, 3),
            (536, 30, 7),
            (551, 40, 5),
            (518, 48, 4),
            (488, 63, 5),
            (466, 68, 3),
            (440, 53, 4),
            (530, 82, 4),
            (551, 73, 6),
            (547, 15, 3),
        ] {
            let petal = match r % 3 {
                0 => 0xfff5fd,
                1 => 0xffc7e5,
                _ => 0xf997c2,
            };
            self.flowers(petal, 0xc45283, x, y, r);
            self.oval(0xffda87, x, y, 1, 1);
        }
        for (x, y) in [
            (241, 44),
            (295, 54),
            (408, 68),
            (386, 96),
            (315, 43),
            (452, 77),
            (520, 102),
            (476, 91),
        ] {
            self.line(0xee91bd, (x, y), (x + 4, y - 3), 2.4);
        }
    }
    fn sea(&mut self, n: bool) {
        self.sky(if n { 0x2c739c } else { 0x8ddafa });
        let water = if n {
            [0x2b7494, 0x1a547c, 0x0c395e, 0x429fbe]
        } else {
            [0x51c3d7, 0x218db6, 0x086492, 0xb4f7f6]
        };
        if n {
            self.stars();
        }
        self.glow(0xffebaf, 368, 62, 47, 0.4);
        self.oval(if n { 0xfff8c9 } else { 0xffcd60 }, 368, 62, 23, 23);
        let land = if n { 0x142e4e } else { 0x164c6a };
        self.hill(
            if n { 0x1f496b } else { 0x579bbc },
            &[
                (0, 103),
                (130, 96),
                (191, 75),
                (244, 88),
                (307, 74),
                (349, 89),
                (421, 80),
                (500, 57),
                (556, 77),
                (556, 120),
                (0, 120),
            ],
        );
        self.rect(water[0], 0, 83, 556, 120);
        for (i, w) in [23, 15, 28, 9, 20, 5, 14, 7].into_iter().enumerate() {
            let y = 84 + i as i32 * 3;
            self.line(
                if n { 0xb3e3f3 } else { 0xffedb6 },
                (367 - w, y),
                (367 + w / 2, y),
                1.5,
            );
        }
        self.shape(
            land,
            &[
                (405, 93),
                (438, 77),
                (460, 77),
                (480, 64),
                (503, 69),
                (526, 63),
                (556, 56),
                (556, 109),
            ],
        );
        let red = if n { 0xf05a47 } else { 0xda3629 };
        let white = if n { 0xffebd7 } else { 0xfffcf2 };
        self.shape(white, &[(480, 31), (493, 31), (499, 76), (473, 76)]);
        self.shape(red, &[(479, 40), (494, 40), (496, 49), (477, 49)]);
        self.shape(red, &[(476, 59), (497, 59), (498, 68), (475, 68)]);
        self.rect(land, 476, 28, 497, 32);
        self.rect(land, 480, 17, 493, 28);
        self.rect(0xffdd78, 482, 19, 491, 27);
        if n {
            self.shape(0x567a88, &[(484, 22), (337, 8), (337, 31)]);
            self.glow(0xffdc73, 486, 23, 20, 0.9);
        }
        self.shape(red, &[(476, 17), (486, 9), (497, 17)]);
        self.rect(land, 485, 5, 487, 10);
        self.rect(land, 484, 69, 489, 76);
        self.rect(white, 508, 59, 527, 69);
        self.shape(red, &[(504, 60), (515, 51), (529, 60)]);
        self.hill(
            water[1],
            &[
                (0, 104),
                (160, 94),
                (234, 104),
                (302, 98),
                (366, 113),
                (448, 92),
                (556, 98),
                (556, 120),
                (0, 120),
            ],
        );
        self.shape(land, &[(237, 91), (304, 91), (293, 100), (246, 100)]);
        self.line(land, (270, 40), (270, 95), 1.5);
        self.shape(white, &[(267, 44), (267, 87), (235, 86), (254, 69)]);
        self.shape(
            if n { 0xff9e75 } else { 0xf15a37 },
            &[(274, 51), (296, 88), (274, 86)],
        );
        self.hill(
            water[2],
            &[
                (0, 110),
                (68, 96),
                (162, 113),
                (250, 100),
                (338, 120),
                (438, 96),
                (512, 107),
                (556, 90),
                (556, 120),
                (0, 120),
            ],
        );
        for (x, y, w) in [
            (41, 102, 21),
            (180, 98, 27),
            (272, 109, 19),
            (338, 115, 41),
            (437, 104, 20),
            (468, 92, 31),
            (146, 112, 27),
            (520, 109, 26),
        ] {
            self.line(water[3], (x, y), (x + w, y - 1), 1.4);
        }
        for (x, y) in [(183, 61), (206, 47), (224, 58), (320, 32)] {
            self.shape(
                if n { 0x87acbc } else { land },
                &[
                    (x - 9, y - 3),
                    (x - 3, y - 2),
                    (x, y),
                    (x + 4, y - 4),
                    (x + 9, y - 5),
                    (x + 4, y - 2),
                    (x, y + 3),
                    (x - 4, y - 1),
                ],
            );
        }
    }
    fn autumn(&mut self, n: bool) {
        self.sky(if n { 0x916039 } else { 0xffdb94 });
        if n {
            self.stars();
        }
        let c = if n {
            [0x794531, 0x98522b, 0xb85a24, 0xe78b2c, 0xffc655, 0x301b23]
        } else {
            [0xf8c674, 0xfcad39, 0xda5117, 0xf58b19, 0xffcf45, 0x65312a]
        };
        self.glow(0xffe17c, 324, 59, 52, 0.55);
        self.oval(if n { 0xffedba } else { 0xfff5ca }, 324, 59, 21, 21);
        self.hill(
            c[0],
            &[
                (0, 119),
                (88, 98),
                (174, 87),
                (235, 74),
                (320, 89),
                (367, 75),
                (425, 85),
                (477, 58),
                (556, 81),
                (556, 120),
                (0, 120),
            ],
        );
        for (x, y, r) in [
            (152, 91, 18),
            (179, 86, 13),
            (204, 85, 17),
            (229, 80, 19),
            (254, 82, 11),
            (269, 81, 9),
            (363, 85, 9),
            (380, 84, 17),
            (399, 79, 20),
            (424, 84, 14),
        ] {
            self.oval(c[(r % 3) as usize], x, y, r, r - 3);
        }
        let pond = if n { 0x5a3a33 } else { 0xf5af54 };
        self.rect(pond, 0, 86, 556, 120);
        for (i, w) in [27, 19, 31, 16, 23, 12, 8, 17, 12, 6]
            .into_iter()
            .enumerate()
        {
            let y = 87 + i as i32 * 3;
            self.line(0xffdf96, (325 - w, y), (323 + w, y), 1.4);
        }
        for (x, y, r) in [
            (15, 90, 44),
            (117, 93, 38),
            (190, 88, 41),
            (206, 98, 26),
            (263, 92, 14),
            (359, 96, 24),
        ] {
            self.line(c[1], (x, y), (x + r, y), 1.4);
        }
        self.hill(
            c[1],
            &[(0, 95), (111, 104), (246, 97), (275, 120), (0, 120)],
        );
        self.hill(
            c[3],
            &[(0, 99), (116, 113), (227, 103), (246, 120), (0, 120)],
        );
        self.hill(
            c[2],
            &[(300, 120), (378, 100), (462, 104), (556, 81), (556, 120)],
        );
        self.hill(
            if n { 0x51262a } else { 0xbd451b },
            &[(351, 120), (425, 105), (516, 113), (556, 94), (556, 120)],
        );
        let ink = c[5];
        // Lakefront lamp and slatted bench
        self.rect(ink, 391, 65, 394, 106);
        self.rect(ink, 388, 102, 397, 106);
        self.shape(
            ink,
            &[(383, 53), (392, 44), (401, 53), (397, 67), (388, 67)],
        );
        self.rect(if n { 0xffdf82 } else { 0xfff8c0 }, 388, 54, 397, 64);
        self.rect(ink, 391, 41, 394, 47);
        if n {
            self.glow(0xffba4e, 392, 59, 26, 0.8);
            self.rect(0xfff0b8, 389, 55, 396, 63);
        }
        for x in [417, 463] {
            self.rect(ink, x, 83, x + 3, 111);
        }
        for y in [84, 89, 94, 101] {
            self.rect(ink, 411, y, 472, y + 3);
        }
        self.shape(
            ink,
            &[
                (495, 115),
                (509, 95),
                (513, 64),
                (496, 43),
                (467, 29),
                (494, 37),
                (509, 46),
                (500, 16),
                (518, 44),
                (536, 23),
                (550, 15),
                (535, 32),
                (522, 54),
                (522, 93),
                (534, 110),
            ],
        );
        for (a, b) in [
            ((512, 62), (466, 49)),
            ((479, 52), (449, 37)),
            ((519, 75), (545, 48)),
            ((492, 30), (465, 13)),
            ((483, 35), (443, 29)),
        ] {
            self.line(ink, a, b, 2.5);
        }
        for (x, y, r) in [
            (436, 21, 18),
            (460, 18, 22),
            (492, 13, 17),
            (531, 14, 20),
            (550, 21, 23),
            (454, 35, 12),
            (481, 36, 15),
            (504, 25, 16),
            (536, 43, 16),
            (544, 59, 12),
            (466, 49, 11),
            (417, 30, 13),
        ] {
            self.oval(c[(r % 3 + 1) as usize], x, y, r, r * 2 / 3);
            for i in 0..9 {
                let t = i as f32 * 2.4;
                let u = x + (t.cos() * r as f32) as i32;
                let v = y + (t.sin() * r as f32 * 0.65) as i32;
                self.oval(c[((i + r) % 4 + 1) as usize], u, v, r / 3, r / 4);
            }
        }
        for (i, (x, y)) in [
            (120, 105),
            (160, 115),
            (192, 59),
            (243, 46),
            (270, 68),
            (292, 29),
            (358, 39),
            (382, 20),
            (405, 51),
            (435, 65),
            (471, 72),
            (499, 88),
            (368, 114),
            (486, 115),
            (540, 109),
        ]
        .into_iter()
        .enumerate()
        {
            self.shape(
                c[2 + i % 3],
                &[
                    (x - 5, y - 2),
                    (x - 2, y - 2),
                    (x - 1, y - 5),
                    (x + 1, y - 1),
                    (x + 5, y - 3),
                    (x + 3, y + 1),
                    (x + 5, y + 2),
                    (x, y + 3),
                    (x - 2, y + 5),
                    (x - 1, y + 2),
                ],
            );
        }
    }
    fn star_lantern(&mut self, x: i32, y: i32, r: i32, n: bool) {
        let mut pt = [(0., 0.); 10];
        let edge = if n { 0xffdc78 } else { 0xc67314 };
        self.glow(0xffad40, x, y, r * 2, 0.48);
        self.rect(edge, x - 1, y, x + 1, y + r + 9);
        self.rect(0xe55430, x - 2, y + r + 5, x + 2, y + r + 15);
        for (i, p) in pt.iter_mut().enumerate() {
            let a = i as f32 * std::f32::consts::PI / 5.;
            let d = r as f32 * if i % 2 == 0 { 1. } else { 0.47 };
            *p = (x as f32 + d * a.sin(), y as f32 - d * a.cos());
        }
        for i in 0..10 {
            let a = pt[i];
            let b = pt[(i + 1) % 10];
            let c = [
                0xff8d22, 0xffbe2d, 0xe3372a, 0xf57632, 0xffb523, 0xff6b1b, 0xffce49, 0xf17732,
                0xde3c23, 0xff6936,
            ][i];
            self.fill_path(c, &[(x as f32, y as f32), a, b]);
            self.line(
                edge,
                (a.0.round() as i32, a.1.round() as i32),
                (b.0.round() as i32, b.1.round() as i32),
                1.2,
            );
        }
        self.glow(0xffef87, x, y, r / 2, 0.98);
    }
    fn moon(&mut self, n: bool) {
        self.sky(if n { 0x54438c } else { 0xffcca6 });
        let gold = if n { 0xffdf86 } else { 0xf59d41 };
        let c = if n {
            [0x55478c, 0x343467, 0x191b3e, 0xffd47b]
        } else {
            [0xc4addd, 0x8b71b4, 0x4f4085, 0xffeb95]
        };
        if n {
            self.stars();
        }
        for (x, y) in [
            (229, 60),
            (270, 44),
            (301, 65),
            (400, 22),
            (413, 56),
            (515, 82),
            (157, 82),
        ] {
            self.sparkle(gold, x, y, 4);
        }
        self.glow(0xffc566, 351, 55, 59, 0.54);
        self.oval(if n { 0xffedaf } else { 0xffc964 }, 351, 55, 36, 36);
        for (x, y, w) in [(329, 46, 6), (343, 34, 4), (364, 72, 9), (371, 63, 4)] {
            self.oval(if n { 0xffe49c } else { 0xffbd59 }, x, y, w, w);
        }
        for (x, y) in [(308, 70), (398, 42), (211, 78)] {
            let cloud = if n { 0x9384ba } else { 0xfff6ea };
            self.oval(cloud, x, y, 28, 3);
            self.oval(cloud, x + 9, y - 4, 9, 6);
            self.oval(cloud, x - 3, y - 2, 6, 4);
            self.line(cloud, (x - 31, y + 7), (x + 8, y + 7), 1.3);
        }
        self.hill(
            c[0],
            &[
                (0, 118),
                (102, 95),
                (184, 112),
                (222, 85),
                (320, 105),
                (390, 74),
                (472, 100),
                (556, 77),
                (556, 120),
                (0, 120),
            ],
        );
        self.temple(279, 80, c[2], c[3]);
        self.hill(
            c[1],
            &[
                (0, 115),
                (138, 104),
                (205, 116),
                (259, 102),
                (308, 113),
                (395, 91),
                (505, 109),
                (556, 84),
                (556, 120),
                (0, 120),
            ],
        );
        for (x, y) in [
            (129, 116),
            (196, 111),
            (241, 110),
            (315, 117),
            (425, 108),
            (468, 105),
            (506, 113),
            (541, 100),
        ] {
            self.rect(c[2], x - 14, y - 6, x + 14, y + 12);
            self.shape(
                c[2],
                &[
                    (x as i16 - 19, y as i16 - 5),
                    (x as i16 - 10, y as i16 - 13),
                    (x as i16 + 10, y as i16 - 13),
                    (x as i16 + 19, y as i16 - 5),
                ],
            );
            for i in [x - 9, x - 3, x + 5] {
                self.rect(c[3], i, y - 3, i + 3, y + 3);
            }
        }
        self.hill(
            c[2],
            &[
                (27, 120),
                (102, 108),
                (213, 116),
                (257, 103),
                (330, 111),
                (393, 93),
                (427, 114),
                (493, 107),
                (556, 106),
                (556, 120),
            ],
        );
        // A small rabbit in silhouette on the ridge
        self.oval(c[2], 380, 90, 10, 12);
        self.oval(c[2], 377, 77, 7, 7);
        self.oval(c[2], 380, 67, 2, 9);
        self.line(c[2], (377, 76), (371, 61), 4.);
        self.oval(c[3], 374, 76, 1, 1);
        self.oval(c[2], 390, 93, 4, 4);
        for (a, b) in [
            ((425, 1), (469, 14)),
            ((469, 14), (517, 15)),
            ((517, 15), (556, 7)),
            ((456, 10), (456, 32)),
            ((514, 15), (514, 44)),
        ] {
            self.line(gold, a, b, 1.3);
        }
        self.star_lantern(456, 45, 19, n);
        self.star_lantern(514, 53, 28, n);
    }
    fn pine(&mut self, x: i16, y: i16, h: i16, c: u32, snow: u32) {
        for i in 0..3 {
            let top = y - h + i * h / 5;
            let w = h * (i + 3) / 15;
            let b = top + h * 3 / 5;
            self.shape(c, &[(x, top), (x - w, b), (x, b - 3), (x + w, b)]);
            if snow != 0 {
                self.shape(
                    snow,
                    &[
                        (x, top),
                        (x - w / 2, top + h * 3 / 10),
                        (x - 1, top + h / 5),
                        (x + w / 2, top + h * 3 / 10),
                    ],
                );
            }
        }
    }
    fn noel(&mut self, n: bool) {
        self.sky(if n { 0x376679 } else { 0xafdce9 });
        let s = if n {
            [0x41778b, 0x76a6bd, 0xb9dceb, 0x133a40, 0x225459]
        } else {
            [0x9bcadf, 0xcdeaf3, 0xffffff, 0x104850, 0x327677]
        };
        let glow = if n { 0xffcc6e } else { 0xffba3f };
        self.glow(0xffe0a0, 312, 51, 40, 0.35);
        self.oval(0xffe6ad, 312, 51, 21, 21);
        self.hill(
            s[0],
            &[
                (0, 110),
                (78, 105),
                (175, 87),
                (273, 100),
                (327, 72),
                (409, 88),
                (450, 65),
                (514, 89),
                (556, 68),
                (556, 120),
                (0, 120),
            ],
        );
        for (x, y, h) in [
            (121, 105, 20),
            (146, 103, 32),
            (167, 103, 24),
            (205, 99, 37),
            (238, 97, 28),
            (288, 97, 20),
            (396, 90, 31),
            (419, 94, 47),
            (443, 89, 28),
            (540, 83, 45),
            (555, 83, 34),
        ] {
            self.pine(x, y, h, s[4], s[2]);
        }
        self.hill(
            s[1],
            &[
                (0, 102),
                (139, 112),
                (189, 96),
                (261, 100),
                (306, 84),
                (375, 94),
                (438, 76),
                (556, 86),
                (556, 120),
                (0, 120),
            ],
        );
        for (x, y, w) in [(225, 87, 17), (277, 89, 22), (360, 75, 28)] {
            let wall = if n { 0x743535 } else { 0xbd3d36 };
            self.rect(wall, x - w, y - 4, x + w, y + 22);
            self.rect(wall, x + 6, y - w, x + 12, y);
            self.shape(
                wall,
                &[
                    ((x - w) as i16, y as i16),
                    (x as i16, (y - w) as i16),
                    ((x + w) as i16, y as i16),
                ],
            );
            self.line(s[2], (x - w - 5, y + 2), (x, y - w - 2), 5.);
            self.line(s[2], (x, y - w - 2), (x + w + 5, y + 2), 5.);
            for dx in [-w / 2, w / 2] {
                self.rect(glow, x + dx - 4, y + 1, x + dx + 4, y + 11);
                self.rect(wall, x + dx, y + 1, x + dx + 1, y + 11);
                if n {
                    self.glow(glow, x + dx, y + 6, 13, 0.68);
                }
            }
            self.oval(glow, x, y - 7, 3, 3);
            self.rect(s[3], x - 3, y + 7, x + 3, y + 24);
        }
        self.hill(
            s[2],
            &[
                (0, 120),
                (150, 110),
                (201, 96),
                (280, 118),
                (388, 88),
                (455, 104),
                (556, 82),
                (556, 120),
            ],
        );
        self.rect(0x754032, 480, 98, 486, 108);
        self.pine(483, 104, 87, if n { 0x117265 } else { s[3] }, 0);
        self.shape(
            if n { 0x085748 } else { 0x20635c },
            &[(483, 38), (461, 85), (483, 81), (505, 85)],
        );
        self.shape(
            if n { 0x0d493f } else { 0x114b48 },
            &[(483, 55), (454, 103), (483, 99), (512, 103)],
        );
        for (x, y, r) in [(483, 15, 9), (469, 51, 3), (506, 86, 3), (455, 94, 3)] {
            self.sparkle(0xffdc65, x, y, r);
        }
        for (x, y) in [
            (481, 36),
            (489, 46),
            (478, 56),
            (492, 58),
            (465, 68),
            (485, 72),
            (499, 67),
            (474, 85),
            (493, 92),
            (459, 82),
        ] {
            let c = if y % 3 == 0 { 0xff5343 } else { 0xffdb55 };
            self.glow(c, x, y, 7, 0.65);
            self.oval(c, x, y, 2, 2);
        }
        self.rect(0xcf3735, 507, 92, 524, 108);
        self.rect(0xffd776, 514, 92, 517, 108);
        self.rect(0xffbc4b, 494, 99, 509, 110);
        self.rect(0xbf2926, 500, 99, 503, 110);
        for i in 0..38 {
            let x = 100 + (i * 97 + 9) % 452;
            let y = 8 + (i * 43 + i * i) % 85;
            let r = if i % 6 == 0 { 2 } else { 1 };
            self.oval(if n { 0xecffff } else { 0xb6dce7 }, x, y, r, r);
        }
    }
}
