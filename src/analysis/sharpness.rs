//! Focus measure: how much a photo changes when it is blurred on purpose (Crété-Roffet et
//! al., "The blur effect", 2007). A sharp picture loses much of its pixel-to-pixel contrast
//! when blurred, a soft one hardly any: `1 − blur`, 0..=1, nearly free of content and
//! contrast, so it is shown on a fixed scale – a photo has the same value in every folder
//! (the owner's decision of 2027-01-01; before, the variance of the Laplacian, a raw value
//! that depended on the content and the size of the subject, shown as the rank in the folder).
//!
//! Per tile, and only the sharpest tiles count, so a deliberately blurred background (bokeh)
//! doesn't pull a sharp subject down. A face's eyes are measured on its eye band brought to
//! one size (`EYE_SIDE`), so a close-up and a group photo compare.

/// Stored with every value; bump when the algorithm or its input size changes. 2: the blur
/// measure (was the variance of the Laplacian).
pub const VERSION: i64 = 2;

const GRID: usize = 8;
const TOP_TILES: usize = 3;
/// The box blur's reach on each side (9 taps, as in the paper).
const REACH: usize = 4;
/// A face's eye band is brought to this side before it is measured (`faces::eye_sharpness`).
pub const EYE_SIDE: u32 = 96;

/// The fixed scale shown: the whole frame's value from `FRAME_ZERO` (0 %) to `FRAME_FULL`
/// (100 %). Measured on a sharp portrait at 2048 px (0.80–0.85) and the same blurred by
/// 1 / 2 / 4 px (0.73 / 0.57 / 0.51), 2027-01-01.
pub const FRAME_ZERO: f32 = 0.45;
pub const FRAME_FULL: f32 = 0.85;
/// The same for the eyes: on 38 faces of the author's photos (2027-01-02) the sharp ones
/// measured 0.45–0.78, the soft ones (moved, out of focus) 0.24–0.44.
pub const EYES_ZERO: f32 = 0.25;
pub const EYES_FULL: f32 = 0.75;

/// The whole frame on the fixed scale, 0..=1.
pub fn frame_scale(value: f32) -> f32 {
    ((value - FRAME_ZERO) / (FRAME_FULL - FRAME_ZERO)).clamp(0.0, 1.0)
}

/// The eyes on their fixed scale, 0..=1.
pub fn eyes_scale(value: f32) -> f32 {
    ((value - EYES_ZERO) / (EYES_FULL - EYES_ZERO)).clamp(0.0, 1.0)
}

pub fn measure(rgb: &[u8], width: u32, height: u32) -> f32 {
    let (w, h) = (width as usize, height as usize);
    if w < 3 || h < 3 || rgb.len() < w * h * 3 {
        return 0.0;
    }
    let luma = luma(rgb);
    let sums = Sums::of(&luma, w, h, GRID);
    let mut tiles: Vec<f32> = sums.iter().map(Sums::sharpness).collect();
    tiles.sort_by(|a, b| b.total_cmp(a));
    let top = &tiles[..TOP_TILES.min(tiles.len())];
    top.iter().sum::<f32>() / top.len().max(1) as f32
}

/// The measure over a whole small picture, such as an eye crop; 0 for an empty one.
pub fn measure_whole(luma: &[f32], w: usize, h: usize) -> f32 {
    if w < 3 || h < 3 || luma.len() < w * h {
        return 0.0;
    }
    Sums::of(luma, w, h, 1)[0].sharpness()
}

/// Per tile and direction (horizontal, vertical): the sum of the neighbour differences of
/// the picture and how much of them the blur takes away.
#[derive(Debug, Default, Clone, Copy)]
struct Sums {
    contrast: [f64; 2],
    lost: [f64; 2],
}

impl Sums {
    /// `grid` × `grid` tiles, row by row.
    fn of(luma: &[f32], w: usize, h: usize, grid: usize) -> Vec<Self> {
        let blurred = [box_blur(luma, w, h, true), box_blur(luma, w, h, false)];
        let mut tiles = vec![Self::default(); grid * grid];
        for y in 0..h {
            let ty = y * grid / h;
            for x in 0..w {
                let tile = &mut tiles[ty * grid + x * grid / w];
                let i = y * w + x;
                for (d, before) in [(0, (x > 0).then(|| i - 1)), (1, (y > 0).then(|| i - w))] {
                    let Some(j) = before else { continue };
                    let sharp = (luma[i] - luma[j]).abs();
                    let soft = (blurred[d][i] - blurred[d][j]).abs();
                    tile.contrast[d] += f64::from(sharp);
                    tile.lost[d] += f64::from((sharp - soft).max(0.0));
                }
            }
        }
        tiles
    }

    /// `1 − blur`, the blur being the larger of the two directions'. A flat tile is all blur.
    fn sharpness(&self) -> f32 {
        let blur = (0..2)
            .map(|d| {
                if self.contrast[d] > 0.0 {
                    (self.contrast[d] - self.lost[d]) / self.contrast[d]
                } else {
                    1.0
                }
            })
            .fold(0.0f64, f64::max);
        (1.0 - blur) as f32
    }
}

/// A 9-tap box blur along rows (`horizontal`) or columns, the edges repeated.
fn box_blur(luma: &[f32], w: usize, h: usize, horizontal: bool) -> Vec<f32> {
    let (len, lines) = if horizontal { (w, h) } else { (h, w) };
    let at = |line: usize, k: usize| {
        if horizontal {
            line * w + k
        } else {
            k * w + line
        }
    };
    let mut out = vec![0.0f32; luma.len()];
    let taps = (2 * REACH + 1) as f32;
    for line in 0..lines {
        let value = |k: isize| luma[at(line, k.clamp(0, len as isize - 1) as usize)];
        let mut sum: f32 = (-(REACH as isize)..=REACH as isize).map(value).sum();
        for k in 0..len {
            out[at(line, k)] = sum / taps;
            sum += value(k as isize + REACH as isize + 1) - value(k as isize - REACH as isize);
        }
    }
    out
}

pub fn luma(rgb: &[u8]) -> Vec<f32> {
    rgb.as_chunks::<3>()
        .0
        .iter()
        .map(|[r, g, b]| 0.299 * f32::from(*r) + 0.587 * f32::from(*g) + 0.114 * f32::from(*b))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn checkerboard(size: usize, cell: usize) -> Vec<u8> {
        (0..size * size)
            .flat_map(|i| {
                let (x, y) = (i % size, i / size);
                let v = if (x / cell + y / cell).is_multiple_of(2) {
                    30
                } else {
                    220
                };
                [v, v, v]
            })
            .collect()
    }

    fn box_blur(rgb: &[u8], size: usize, radius: usize) -> Vec<u8> {
        let mut out = rgb.to_vec();
        for y in 0..size {
            for x in 0..size {
                let (mut sum, mut n) = (0u32, 0u32);
                for yy in y.saturating_sub(radius)..(y + radius + 1).min(size) {
                    for xx in x.saturating_sub(radius)..(x + radius + 1).min(size) {
                        sum += u32::from(rgb[(yy * size + xx) * 3]);
                        n += 1;
                    }
                }
                let v = (sum / n) as u8;
                out[(y * size + x) * 3..(y * size + x) * 3 + 3].copy_from_slice(&[v, v, v]);
            }
        }
        out
    }

    #[test]
    fn sharp_beats_blurred() {
        let sharp = checkerboard(128, 16);
        let blurred = box_blur(&sharp, 128, 2);
        let flat = vec![128u8; 128 * 128 * 3];
        let (s, b, f) = (
            measure(&sharp, 128, 128),
            measure(&blurred, 128, 128),
            measure(&flat, 128, 128),
        );
        assert!(s > b + 0.2, "sharp {s} vs blurred {b}");
        assert!(b > f, "blurred {b} vs flat {f}");
        assert_eq!(f, 0.0);
    }

    #[test]
    fn a_sharp_subject_wins_over_an_evenly_soft_frame() {
        // Blurred everywhere except one corner (subject in focus, bokeh around it).
        let sharp = checkerboard(128, 4);
        let mut subject = box_blur(&sharp, 128, 3);
        for y in 0..40 {
            let row = y * 128 * 3;
            subject[row..row + 40 * 3].copy_from_slice(&sharp[row..row + 40 * 3]);
        }
        let soft = box_blur(&sharp, 128, 1);
        assert!(measure(&subject, 128, 128) > measure(&soft, 128, 128));
    }

    /// The value does not follow the picture's size: the same content at half the size
    /// measures about the same (the raw value of old grew fourfold).
    #[test]
    fn the_value_keeps_to_the_content_not_its_size() {
        let small = checkerboard(64, 2);
        let large = checkerboard(128, 4);
        let (s, l) = (measure(&small, 64, 64), measure(&large, 128, 128));
        assert!((s - l).abs() < 0.1, "small {s} vs large {l}");
    }

    #[test]
    fn the_scales_are_fixed() {
        assert_eq!(frame_scale(FRAME_ZERO), 0.0);
        assert_eq!(frame_scale(FRAME_FULL), 1.0);
        assert_eq!(frame_scale(2.0), 1.0);
        assert!((frame_scale(0.65) - 0.5).abs() < 1e-6);
        assert!((eyes_scale(0.50) - 0.5).abs() < 1e-6);
    }
}
