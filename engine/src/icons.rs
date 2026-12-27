//! Control artwork. Each row reads left to right, exactly one bit per cell.
//! Blank rows and columns are part of the alignment box.
use crate::Glyph;

const fn mask(rows: [&[u8; 9]; 9]) -> [u16; 9] {
    let mut bits = [0; 9];
    let mut y = 0;
    while y < 9 {
        let mut x = 0;
        while x < 9 {
            match rows[y][x] {
                b'#' => bits[y] |= 256 >> x,
                b'.' => {}
                _ => panic!("invalid icon cell"),
            }
            x += 1;
        }
        y += 1;
    }
    bits
}

impl Glyph {
    /// Nine scanlines, with the leftmost pixel in bit eight.
    pub fn rows(self) -> [u16; 9] {
        match self {
            Self::Play => {
                const {
                    mask([
                        b".........",
                        b"..#......",
                        b"..###....",
                        b"..#####..",
                        b"..#######",
                        b"..#####..",
                        b"..###....",
                        b"..#......",
                        b".........",
                    ])
                }
            }
            Self::Pause => {
                const {
                    mask([
                        b".........",
                        b".##...##.",
                        b".##...##.",
                        b".##...##.",
                        b".##...##.",
                        b".##...##.",
                        b".##...##.",
                        b".##...##.",
                        b".........",
                    ])
                }
            }
            Self::Stop => [0, 0xfe, 0xfe, 0xfe, 0xfe, 0xfe, 0xfe, 0xfe, 0],
            Self::Copy => {
                const {
                    mask([
                        b"...######",
                        b"...#....#",
                        b"...#....#",
                        b"######..#",
                        b"#....#..#",
                        b"#....####",
                        b"#....#...",
                        b"#....#...",
                        b"######...",
                    ])
                }
            }
            Self::Done => {
                const {
                    mask([
                        b".........",
                        b"........#",
                        b".......##",
                        b"......##.",
                        b"#....##..",
                        b"##..##...",
                        b".####....",
                        b"..##.....",
                        b".........",
                    ])
                }
            }
            Self::Pencil => {
                const {
                    mask([
                        b"......##.",
                        b".....####",
                        b"....#.###",
                        b"...###.#.",
                        b"..#####..",
                        b".#####...",
                        b"..###....",
                        b"#..#.....",
                        b"##.......",
                    ])
                }
            }
            Self::Hash => {
                const {
                    mask([
                        b"..#...#..",
                        b"..#...#..",
                        b"#########",
                        b"..#...#..",
                        b"..#...#..",
                        b"..#...#..",
                        b"#########",
                        b"..#...#..",
                        b"..#...#..",
                    ])
                }
            }
            Self::HeartOutline => {
                const {
                    mask([
                        b".##...##.",
                        b"#..#.#..#",
                        b"#...#...#",
                        b"#.......#",
                        b"#.......#",
                        b".#.....#.",
                        b"..#...#..",
                        b"...#.#...",
                        b"....#....",
                    ])
                }
            }
            Self::Heart => {
                const {
                    mask([
                        b".##...##.",
                        b"####.####",
                        b"#########",
                        b"#########",
                        b"#########",
                        b".#######.",
                        b"..#####..",
                        b"...###...",
                        b"....#....",
                    ])
                }
            }
            Self::Sine => {
                const {
                    mask([
                        b".........",
                        b"..#......",
                        b".#.#.....",
                        b"#..#.....",
                        b"#...#...#",
                        b".....#..#",
                        b".....#.#.",
                        b"......#..",
                        b".........",
                    ])
                }
            }
            Self::Triangle => {
                const {
                    mask([
                        b".........",
                        b".........",
                        b"..#...#..",
                        b"..#...#..",
                        b".#.#.#.#.",
                        b".#.#.#.#.",
                        b"#...#...#",
                        b".........",
                        b".........",
                    ])
                }
            }
            Self::Square => {
                const {
                    mask([
                        b".........",
                        b".........",
                        b"#####...#",
                        b"#...#...#",
                        b"#...#...#",
                        b"#...#...#",
                        b"#...#####",
                        b".........",
                        b".........",
                    ])
                }
            }
            Self::Feather => {
                const {
                    mask([
                        b".....###.",
                        b"....#####",
                        b"...###.##",
                        b"..###.###",
                        b".###.###.",
                        b".##.##...",
                        b".#.###...",
                        b".##......",
                        b"#........",
                    ])
                }
            }
            Self::Bolt => {
                const {
                    mask([
                        b".....##..",
                        b"....##...",
                        b"...###...",
                        b"..###....",
                        b".#######.",
                        b"....###..",
                        b"...###...",
                        b"...##....",
                        b"..##.....",
                    ])
                }
            }
            Self::Bounce => {
                const {
                    mask([
                        b"...###...",
                        b"..#####..",
                        b"..#####..",
                        b"..#####..",
                        b"...###...",
                        b".........",
                        b".#.....#.",
                        b"..#...#..",
                        b"...###...",
                    ])
                }
            }
            Self::Sunset => [0x10, 0x92, 0x44, 0x38, 0x7c, 0xfe, 0, 0x1ff, 0x38],
            Self::Moon => {
                const {
                    mask([
                        b"...##....",
                        b"..##.....",
                        b".##....#.",
                        b"###...###",
                        b"###....#.",
                        b"####.....",
                        b".####...#",
                        b"..######.",
                        b"...####..",
                    ])
                }
            }
            Self::Sunrise => [0x10, 0x38, 0x54, 0x10, 0, 0x38, 0x7c, 0, 0x1ff],
            Self::Star => [0x10, 0x10, 0x38, 0x7c, 0x1ff, 0x7c, 0x38, 0x10, 0x10],
            Self::Cat => [
                0x101, 0x183, 0x1ff, 0x1ff, 0x1bb, 0x1bb, 0x1ff, 0x0fe, 0x07c,
            ],
            Self::Hills => {
                const {
                    mask([
                        b"......##.",
                        b"......##.",
                        b"..#......",
                        b".###.....",
                        b"#####..#.",
                        b"######.##",
                        b"#########",
                        b"#########",
                        b".........",
                    ])
                }
            }
            Self::Custom(rows) => rows,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Glyph::*;

    #[test]
    fn icons_preserve_their_axes() {
        for icon in [
            Pause,
            Stop,
            HeartOutline,
            Heart,
            Hash,
            Triangle,
            Bounce,
            Sunrise,
            Sunset,
            Star,
            Cat,
        ] {
            for row in icon.rows() {
                assert_eq!(row, row.reverse_bits() >> 7, "{icon:?}");
            }
        }
        for icon in [Play, Pause, Stop, Hash, Star] {
            let mut rows = icon.rows();
            rows.reverse();
            assert_eq!(rows, icon.rows(), "{icon:?}");
        }
        for icon in [Sine, Square, Bolt] {
            let mut rows = icon.rows();
            rows.reverse();
            assert_eq!(
                rows.map(|row| row.reverse_bits() >> 7),
                icon.rows(),
                "{icon:?}"
            );
        }
    }

    #[test]
    fn filling_the_heart_keeps_the_same_contour() {
        for (edge, fill) in HeartOutline.rows().into_iter().zip(Heart.rows()) {
            assert_eq!(edge & fill, edge);
            assert_eq!(edge.leading_zeros(), fill.leading_zeros());
            assert_eq!(edge.trailing_zeros(), fill.trailing_zeros());
        }
    }
}
