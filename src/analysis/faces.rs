//! Face detection (YuNet) and sharpness around the eyes.
//!
//! For portraits with shallow depth of field the tile-based sharpness can mislead: skin has
//! little texture and a small subject covers few tiles. What matters is whether the eyes are
//! in focus, so the Laplacian variance is measured in small squares around them.
//!
//! YuNet (OpenCV Zoo, MIT) is tiny and embedded. Input: 640 × 640, BGR, 0–255, no
//! normalisation; outputs per stride 8/16/32: class and objectness scores, box and five
//! landmarks (eyes, nose, mouth corners), all relative to the anchor cell.

use anyhow::{Context as _, Result, anyhow};
use ort::session::Session;
use ort::value::Tensor;

use crate::analysis::sharpness;
use crate::decode;

/// Stored with every value; bump when the detector or the eye measure changes. 3: the eye
/// band of the face instead of a square around each eye point (2027-01-02).
pub const VERSION: i64 = 3;

static MODEL: &[u8] = include_bytes!("face_detection_yunet_2023mar.onnx");
const INPUT: u32 = 640;
const STRIDES: [u32; 3] = [8, 16, 32];
const SCORE_THRESHOLD: f32 = 0.6;
const NMS_IOU: f32 = 0.3;
/// Faces narrower than this (in the analysis image) are too small for a meaningful measure.
const MIN_FACE_WIDTH: f32 = 40.0;
/// The eyes are measured only on a face at least this wide (its eye band 84 px): a smaller
/// one's band would be enlarged to `sharpness::EYE_SIDE`, and enlarging makes any face look
/// soft. Checked on ~800 photos of three folders (2027-01-02): below it the soft verdicts
/// were mostly sharp faces in group photos, sunglasses, ski goggles, a toy figure and boxes
/// on no face at all.
const EYES_MIN_WIDTH: f32 = 120.0;
/// The eyes are measured only on a face YuNet is this sure of – the faces grid keeps every
/// face from `SCORE_THRESHOLD`. On 314 faces of three folders (2027-01-02) hair, walls, cups,
/// a dog and the backs of heads scored 0.60–0.91 (median 0.76), sharp faces 0.90 and more in
/// nine of ten.
const EYES_MIN_SCORE: f32 = 0.85;
/// The eyes of a box between two faces lie further apart than this share of its width (see
/// `bridges`). Measured on the author's index on 2026-10-05 (2115 faces): the bridges have
/// 0.57–0.71, the closest real face that has an eye in a stronger one's box 0.49 (a child
/// against its mother's cheek).
const BRIDGE_EYE_SPAN: f32 = 0.53;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Face {
    pub score: f32,
    /// x, y, width, height
    pub bbox: [f32; 4],
    /// Right eye, left eye, nose, right and left mouth corner.
    pub landmarks: [[f32; 2]; 5],
}

/// The faces as the index keeps them (`Db::put_face_rows`): in 0..1 of the image they were
/// found on, each with its own eye measure (`None` below `EYES_MIN_WIDTH`).
pub fn rows(found: &[Face], rgb: &[u8], width: u32, height: u32) -> Vec<crate::db::FaceRow> {
    let (w, h) = (width.max(1) as f32, height.max(1) as f32);
    found
        .iter()
        .map(|face| {
            let [x, y, fw, fh] = face.bbox;
            crate::db::FaceRow {
                score: face.score,
                bbox: [x / w, y / h, fw / w, fh / h],
                landmarks: face.landmarks.map(|[lx, ly]| [lx / w, ly / h]),
                eyes: eye_sharpness(rgb, width, height, std::slice::from_ref(face)),
            }
        })
        .collect()
}

/// Whether a face (in 0..1 of an image `width` wide) is large enough to measure its eyes, at
/// the analysis size.
pub fn measurable(bbox_w: f32, analysis_width: u32) -> bool {
    bbox_w * analysis_width as f32 >= MIN_FACE_WIDTH
}

/// Raw network outputs of one stride.
pub struct StrideOutput<'a> {
    pub stride: u32,
    pub cls: &'a [f32],
    pub obj: &'a [f32],
    pub bbox: &'a [f32],
    pub kps: &'a [f32],
}

pub struct FaceDetector {
    session: Session,
}

impl FaceDetector {
    /// CPU on purpose: the model takes a few milliseconds, the GPU is busy with the big ones.
    pub fn load() -> Result<Self> {
        let session = super::models::session_builder()?
            .commit_from_memory(MODEL)
            .map_err(|e| anyhow!("{e}"))
            .context("cannot load the face detector")?;
        Ok(Self { session })
    }

    /// Faces in the coordinates of the given RGB8 image.
    pub fn detect(&mut self, rgb: &[u8], width: u32, height: u32) -> Result<Vec<Face>> {
        // Letterbox: scale the long side to 640, pad the rest with black.
        let scale = INPUT as f32 / width.max(height) as f32;
        let (w, h) = (
            ((width as f32 * scale).round() as u32).clamp(1, INPUT),
            ((height as f32 * scale).round() as u32).clamp(1, INPUT),
        );
        let small = decode::resize_rgb(rgb.to_vec(), width, height, w, h)?;
        let plane = (INPUT * INPUT) as usize;
        let mut input = vec![0.0f32; 3 * plane];
        for y in 0..h as usize {
            for x in 0..w as usize {
                let s = (y * w as usize + x) * 3;
                let d = y * INPUT as usize + x;
                // BGR order.
                input[d] = f32::from(small[s + 2]);
                input[plane + d] = f32::from(small[s + 1]);
                input[2 * plane + d] = f32::from(small[s]);
            }
        }
        let tensor = Tensor::from_array(([1usize, 3, INPUT as usize, INPUT as usize], input))
            .map_err(|e| anyhow!("{e}"))?;
        let outputs = self
            .session
            .run(ort::inputs!["input" => tensor])
            .map_err(|e| anyhow!("{e}"))?;
        let get = |name: String| -> Result<&[f32]> {
            Ok(outputs[name.as_str()]
                .try_extract_tensor::<f32>()
                .map_err(|e| anyhow!("{e}"))?
                .1)
        };
        let mut faces = Vec::new();
        for stride in STRIDES {
            faces.extend(decode_stride(
                &StrideOutput {
                    stride,
                    cls: get(format!("cls_{stride}"))?,
                    obj: get(format!("obj_{stride}"))?,
                    bbox: get(format!("bbox_{stride}"))?,
                    kps: get(format!("kps_{stride}"))?,
                },
                SCORE_THRESHOLD,
            ));
        }
        let back = 1.0 / scale;
        Ok(without_bridges(non_maximum_suppression(faces, NMS_IOU))
            .into_iter()
            .map(|f| Face {
                score: f.score,
                bbox: f.bbox.map(|v| v * back),
                landmarks: f.landmarks.map(|[x, y]| [x * back, y * back]),
            })
            .collect())
    }
}

/// A box YuNet puts between two neighbours in a group photo – their faces are only about
/// 14 px wide at its 640 px input. Its "eyes" are one eye of each, so they lie further apart
/// than a face's own, and exactly one of them is inside a face found with more confidence
/// whose box it overlaps. NMS keeps it: it overlaps each neighbour only partly. Without this
/// the faces grid showed both people twice.
fn bridges(face: &Face, others: &[Face]) -> bool {
    let [right, left] = [face.landmarks[0], face.landmarks[1]];
    let span = (right[0] - left[0]).hypot(right[1] - left[1]) / face.bbox[2].max(f32::EPSILON);
    let inside = |[x, y]: [f32; 2], [bx, by, bw, bh]: [f32; 4]| {
        (bx..=bx + bw).contains(&x) && (by..=by + bh).contains(&y)
    };
    span > BRIDGE_EYE_SPAN
        && others.iter().any(|other| {
            other.score > face.score
                && iou(&face.bbox, &other.bbox) > 0.0
                && inside(right, other.bbox) != inside(left, other.bbox)
        })
}

/// The faces without the boxes between two of them (`bridges`), each judged against all
/// found – a bridge may be the stronger neighbour of a weaker one.
pub fn without_bridges(faces: Vec<Face>) -> Vec<Face> {
    let keep: Vec<bool> = faces.iter().map(|face| !bridges(face, &faces)).collect();
    faces
        .into_iter()
        .zip(keep)
        .filter_map(|(face, keep)| keep.then_some(face))
        .collect()
}

/// Stored faces (0..1 of an image `width` × `height`) without the bridges. The index kept
/// them before 1.9.0; they are left out where the faces show instead of analysing every photo
/// again – the face count only decides "people or not", and a bridge needs two real faces.
pub fn rows_without_bridges(
    rows: Vec<crate::db::FaceRow>,
    width: u32,
    height: u32,
) -> Vec<crate::db::FaceRow> {
    let (w, h) = (width.max(1) as f32, height.max(1) as f32);
    let faces: Vec<Face> = rows
        .iter()
        .map(|row| {
            let [x, y, bw, bh] = row.bbox;
            Face {
                score: row.score,
                bbox: [x * w, y * h, bw * w, bh * h],
                landmarks: row.landmarks.map(|[lx, ly]| [lx * w, ly * h]),
            }
        })
        .collect();
    rows.into_iter()
        .zip(&faces)
        .filter_map(|(row, face)| (!bridges(face, &faces)).then_some(row))
        .collect()
}

/// Decodes one stride's anchors (OpenCV's FaceDetectorYN post-processing).
pub fn decode_stride(out: &StrideOutput<'_>, threshold: f32) -> Vec<Face> {
    let cols = (INPUT / out.stride) as usize;
    let s = out.stride as f32;
    let mut faces = Vec::new();
    for (idx, (&cls, &obj)) in out.cls.iter().zip(out.obj).enumerate() {
        let score = (cls.clamp(0.0, 1.0) * obj.clamp(0.0, 1.0)).sqrt();
        if score < threshold {
            continue;
        }
        let (row, col) = ((idx / cols) as f32, (idx % cols) as f32);
        let b = &out.bbox[idx * 4..idx * 4 + 4];
        let (cx, cy) = ((col + b[0]) * s, (row + b[1]) * s);
        let (w, h) = (b[2].exp() * s, b[3].exp() * s);
        let k = &out.kps[idx * 10..idx * 10 + 10];
        faces.push(Face {
            score,
            bbox: [cx - w / 2.0, cy - h / 2.0, w, h],
            landmarks: std::array::from_fn(|n| [(k[2 * n] + col) * s, (k[2 * n + 1] + row) * s]),
        });
    }
    faces
}

fn iou(a: &[f32; 4], b: &[f32; 4]) -> f32 {
    let x1 = a[0].max(b[0]);
    let y1 = a[1].max(b[1]);
    let x2 = (a[0] + a[2]).min(b[0] + b[2]);
    let y2 = (a[1] + a[3]).min(b[1] + b[3]);
    let inter = (x2 - x1).max(0.0) * (y2 - y1).max(0.0);
    let union = a[2] * a[3] + b[2] * b[3] - inter;
    if union <= 0.0 { 0.0 } else { inter / union }
}

pub fn non_maximum_suppression(mut faces: Vec<Face>, threshold: f32) -> Vec<Face> {
    faces.sort_by(|a, b| b.score.total_cmp(&a.score));
    let mut kept: Vec<Face> = Vec::new();
    for face in faces {
        if kept.iter().all(|k| iou(&k.bbox, &face.bbox) < threshold) {
            kept.push(face);
        }
    }
    kept
}

/// How sharp the eyes of the largest face are (`sharpness::measure_whole`, 0..=1): its eye
/// band – 15–85 % of the box wide, 20–60 % of it high – brought to `sharpness::EYE_SIDE`, so
/// the face's size in the picture hardly changes the value. The band, not squares around the
/// two eye points: on a turned or moved face YuNet puts an eye point beside the face, and its
/// square measured the sharp background (2027-01-02, a moved face in front of a sharp table
/// read as sharp; small faces, whose squares were enlarged, read as soft). `None` without a
/// face of `EYES_MIN_WIDTH` and `EYES_MIN_SCORE` that faces the camera (`facing`).
pub fn eye_sharpness(rgb: &[u8], width: u32, height: u32, faces: &[Face]) -> Option<f32> {
    let face = faces
        .iter()
        .filter(|f| f.bbox[2] >= EYES_MIN_WIDTH && f.score >= EYES_MIN_SCORE && facing(f))
        .max_by(|a, b| (a.bbox[2] * a.bbox[3]).total_cmp(&(b.bbox[2] * b.bbox[3])))?;
    let [x, y, w, h] = face.bbox;
    let x0 = (x + w * 0.15).max(0.0) as u32;
    let y0 = (y + h * 0.2).max(0.0) as u32;
    let x1 = ((x + w * 0.85).max(0.0) as u32).min(width);
    let y1 = ((y + h * 0.6).max(0.0) as u32).min(height);
    if x1 < x0 + 3 || y1 < y0 + 3 {
        return None;
    }
    let image = image::RgbImage::from_raw(width, height, rgb.to_vec())?;
    let band = image::imageops::crop_imm(&image, x0, y0, x1 - x0, y1 - y0).to_image();
    let side = sharpness::EYE_SIDE;
    let band = image::imageops::resize(&band, side, side, image::imageops::FilterType::Lanczos3);
    let luma = sharpness::luma(band.as_raw());
    Some(sharpness::measure_whole(
        &luma,
        side as usize,
        side as usize,
    ))
}

/// Whether a face's five points lie as on a face turned towards the camera: both eyes inside
/// its box, as far apart as a face's eyes (0.28–0.62 of its width), the nose between them and
/// below, the mouth below the nose. A head turned away, a back of a head or a box on no face
/// at all fails – their eye points are one above the other or outside the box (2027-01-02:
/// 17 of 29 such boxes failed, 12 of 187 sharp faces).
fn facing(face: &Face) -> bool {
    let [x, y, w, h] = face.bbox;
    if w <= 0.0 || h <= 0.0 {
        return false;
    }
    let rel = face.landmarks.map(|[lx, ly]| [(lx - x) / w, (ly - y) / h]);
    let [right, left, nose, mouth_r, mouth_l] = rel;
    let inside = |[px, py]: [f32; 2]| (0.0..=1.0).contains(&px) && (0.0..=1.0).contains(&py);
    let span = (left[0] - right[0]).hypot(left[1] - right[1]);
    let eyes_y = (right[1] + left[1]) / 2.0;
    let mouth_y = (mouth_r[1] + mouth_l[1]) / 2.0;
    let (low, high) = (right[0].min(left[0]), right[0].max(left[0]));
    inside(right)
        && inside(left)
        && (0.28..=0.62).contains(&span)
        && (low - 0.05..=high + 0.05).contains(&nose[0])
        && eyes_y < nose[1]
        && nose[1] < mouth_y
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Paints a face's box and its five points into an RGB image.
    fn mark(rgb: &mut [u8], width: u32, height: u32, face: &Face) {
        let mut dot = |x: f32, y: f32, colour: [u8; 3], radius: i32| {
            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    let (px, py) = (x as i32 + dx, y as i32 + dy);
                    if px >= 0 && py >= 0 && (px as u32) < width && (py as u32) < height {
                        let at = ((py as u32 * width + px as u32) * 3) as usize;
                        rgb[at..at + 3].copy_from_slice(&colour);
                    }
                }
            }
        };
        let [x, y, w, h] = face.bbox;
        let steps = (2.0 * (w + h)) as i32;
        for i in 0..=steps {
            let t = i as f32 / steps.max(1) as f32;
            for (px, py) in [
                (x + t * w, y),
                (x + t * w, y + h),
                (x, y + t * h),
                (x + w, y + t * h),
            ] {
                dot(px, py, [40, 220, 90], 1);
            }
        }
        for (i, [lx, ly]) in face.landmarks.iter().enumerate() {
            let colour = if i < 2 { [240, 40, 40] } else { [60, 120, 255] };
            dot(*lx, *ly, colour, 3);
        }
    }

    /// Roadmap 6: the detector on real photos. `CERNO_FACES_CHECK=<n>` takes n photos the index
    /// saw faces on – half with one face, half with several – and n / 4 with none, from the live
    /// index opened **read-only**, detects again on the analysis decode and writes each photo with
    /// its boxes (green) and points (eyes red) into `CERNO_FACES_OUT`, a folder outside the
    /// photos. One line per photo on stdout (`--nocapture`). Writes nothing else.
    #[test]
    #[ignore]
    fn faces_on_real_photos() {
        use rusqlite::{Connection, OpenFlags};
        let Ok(count) = std::env::var("CERNO_FACES_CHECK") else {
            return;
        };
        let count: usize = count.parse().expect("CERNO_FACES_CHECK is a number");
        let out =
            std::path::PathBuf::from(std::env::var("CERNO_FACES_OUT").expect("CERNO_FACES_OUT"));
        std::fs::create_dir_all(&out).expect("output folder");
        let db = crate::paths::database_path().expect("index path");
        let conn = Connection::open_with_flags(&db, OpenFlags::SQLITE_OPEN_READ_ONLY)
            .expect("index, read-only");
        let pick = |filter: &str, n: usize| -> Vec<(String, i64)> {
            let mut stmt = conn
                .prepare(&format!(
                    "SELECT MIN(f.path), i.faces FROM files f JOIN images i ON i.fingerprint = f.fingerprint
                     WHERE {filter} AND f.path NOT LIKE '%.originals%'
                     GROUP BY f.fingerprint ORDER BY random() LIMIT {}",
                    n * 3
                ))
                .expect("query");
            stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
                .expect("rows")
                .filter_map(Result::ok)
                .filter(|(path, _): &(String, i64)| std::path::Path::new(path).is_file())
                .take(n)
                .collect()
        };
        let mut photos = pick("i.faces = 1", count / 2);
        photos.extend(pick("i.faces > 1", count - count / 2));
        photos.extend(pick("i.faces = 0", count / 4));
        let mut detector = FaceDetector::load().expect("detector");
        for (i, (path, stored)) in photos.iter().enumerate() {
            let path = std::path::Path::new(path);
            let Ok(bytes) = std::fs::read(path) else {
                continue;
            };
            let Some(format) = crate::library::format_of(path) else {
                continue;
            };
            let meta = crate::metadata::read_for(path, &bytes);
            let Ok(mut image) =
                decode::decode_for_display(&bytes, format, meta.orientation, [2048, 2048])
            else {
                println!("{path:?}: cannot decode");
                continue;
            };
            let (w, h) = (image.width, image.height);
            let found = detector.detect(&image.rgb, w, h).expect("detect");
            let eyes = eye_sharpness(&image.rgb, w, h, &found);
            let sizes: Vec<String> = found
                .iter()
                .map(|f| format!("{:.0}px/{:.2}", f.bbox[2], f.score))
                .collect();
            println!(
                "{i:02} stored {stored} found {} eyes {:?} [{}] {}",
                found.len(),
                eyes.map(|e| e.round()),
                sizes.join(" "),
                path.display()
            );
            for face in &found {
                mark(&mut image.rgb, w, h, face);
            }
            let jpeg = crate::edit::encode_jpeg(w, h, &image.rgb).expect("encode");
            std::fs::write(out.join(format!("{i:02}-{}f.jpg", found.len())), jpeg).expect("write");
        }
    }

    /// A single confident anchor in the stride-32 grid decodes to the expected box and eyes.
    #[test]
    fn decodes_one_anchor() {
        let cells = (INPUT / 32 * INPUT / 32) as usize;
        let idx = 3 * 20 + 5; // row 3, column 5
        let mut cls = vec![0.0; cells];
        let mut obj = vec![0.0; cells];
        let mut bbox = vec![0.0; cells * 4];
        let mut kps = vec![0.0; cells * 10];
        cls[idx] = 0.9;
        obj[idx] = 0.9;
        // Centre at the cell origin + 0.5 cell, size e^0 · 32 = 32 px.
        bbox[idx * 4..idx * 4 + 4].copy_from_slice(&[0.5, 0.5, 0.0, 0.0]);
        kps[idx * 10] = 0.25; // right eye x offset
        kps[idx * 10 + 1] = 0.25;
        let faces = decode_stride(
            &StrideOutput {
                stride: 32,
                cls: &cls,
                obj: &obj,
                bbox: &bbox,
                kps: &kps,
            },
            SCORE_THRESHOLD,
        );
        assert_eq!(faces.len(), 1);
        let face = faces[0];
        assert!((face.score - 0.9).abs() < 1e-6);
        assert_eq!(face.bbox, [160.0, 96.0, 32.0, 32.0]);
        assert_eq!(face.landmarks[0], [168.0, 104.0]);
    }

    #[test]
    fn suppresses_overlapping_boxes() {
        let face = |score, x| Face {
            score,
            bbox: [x, 0.0, 100.0, 100.0],
            landmarks: [[0.0; 2]; 5],
        };
        let kept = non_maximum_suppression(
            vec![face(0.7, 10.0), face(0.9, 0.0), face(0.8, 500.0)],
            NMS_IOU,
        );
        assert_eq!(kept.len(), 2);
        assert_eq!(kept[0].score, 0.9);
        assert_eq!(kept[1].score, 0.8);
    }

    /// A box between two faces goes – its eyes are one of each; a child's face against its
    /// mother's cheek and a small face whose eyes are wide for its box stay.
    #[test]
    fn a_box_between_two_faces_goes() {
        let face = |score, x: f32, eyes: [f32; 2]| Face {
            score,
            bbox: [x, 100.0, 40.0, 40.0],
            landmarks: [
                [eyes[0], 115.0],
                [eyes[1], 115.0],
                [x + 20.0, 125.0],
                [x + 12.0, 132.0],
                [x + 28.0, 132.0],
            ],
        };
        let mother = face(0.85, 100.0, [110.0, 128.0]);
        let child = face(0.80, 150.0, [160.0, 178.0]);
        // Its right eye is the mother's left one, its left eye the child's right one: 0.625.
        let bridge = face(0.65, 125.0, [128.0, 153.0]);
        let kept = without_bridges(vec![mother, bridge, child]);
        assert_eq!(kept, vec![mother, child]);

        // A cheek against a cheek: one eye in the stronger box, but a face's span (0.45).
        let cheek = face(0.65, 130.0, [136.0, 154.0]);
        assert_eq!(without_bridges(vec![mother, cheek]).len(), 2);
        // Wide eyes for its box, but none of them in another face (small faces have 0.55–0.65).
        let small = face(0.65, 300.0, [305.0, 331.0]);
        assert_eq!(without_bridges(vec![mother, small]).len(), 2);
        // The stronger of the two is never the bridge.
        let strong = face(0.9, 125.0, [128.0, 153.0]);
        assert_eq!(without_bridges(vec![mother, strong]).len(), 2);
    }

    /// Stored rows are in 0..1 of width and height separately: the eye span is measured in
    /// pixels, so a wide photo doesn't stretch it.
    #[test]
    fn stored_bridges_are_measured_in_pixels() {
        // Pixels of a 2000 × 1000 photo → 0..1.
        let row = |score, x: f32, eyes: [[f32; 2]; 2]| crate::db::FaceRow {
            score,
            bbox: [x / 2000.0, 0.1, 40.0 / 2000.0, 40.0 / 1000.0],
            landmarks: [
                eyes[0],
                eyes[1],
                [x + 20.0, 125.0],
                [x + 12.0, 132.0],
                [x + 28.0, 132.0],
            ]
            .map(|[px, py]| [px / 2000.0, py / 1000.0]),
            eyes: None,
        };
        let mother = row(0.85, 100.0, [[110.0, 115.0], [128.0, 115.0]]);
        let child = row(0.80, 150.0, [[160.0, 115.0], [178.0, 115.0]]);
        let bridge = row(0.65, 125.0, [[128.0, 115.0], [153.0, 115.0]]);
        // A tilted face against the mother's: 14 × 10 px apart, 0.43 of its width – in 0..1
        // units the photo's 2:1 would double the 10 px and make it 0.61, a bridge.
        let tilted = row(0.65, 130.0, [[136.0, 113.0], [150.0, 123.0]]);
        assert_eq!(
            rows_without_bridges(vec![mother, bridge, child, tilted], 2000, 1000),
            vec![mother, child, tilted]
        );
    }

    #[test]
    fn detector_runs_and_finds_nothing_in_noise_free_grey() {
        let mut detector = FaceDetector::load().unwrap();
        let faces = detector
            .detect(&vec![128u8; 300 * 200 * 3], 300, 200)
            .unwrap();
        assert!(faces.is_empty());
    }

    #[test]
    fn only_a_face_turned_to_the_camera_counts() {
        let face = |landmarks| Face {
            score: 0.9,
            bbox: [0.0, 0.0, 100.0, 100.0],
            landmarks,
        };
        let front = [
            [30.0, 40.0],
            [70.0, 40.0],
            [50.0, 60.0],
            [35.0, 80.0],
            [65.0, 80.0],
        ];
        assert!(facing(&face(front)));
        // A head turned away: the eyes close together, one nearly above the other.
        let away = [
            [60.0, 40.0],
            [64.0, 48.0],
            [70.0, 60.0],
            [62.0, 80.0],
            [66.0, 82.0],
        ];
        assert!(!facing(&face(away)));
        // An eye point outside the box (beside a moved face).
        let outside = [
            [-10.0, 40.0],
            [40.0, 40.0],
            [20.0, 60.0],
            [5.0, 80.0],
            [35.0, 80.0],
        ];
        assert!(!facing(&face(outside)));
        // Upside down: the mouth above the nose.
        let upside = [
            [30.0, 70.0],
            [70.0, 70.0],
            [50.0, 50.0],
            [35.0, 20.0],
            [65.0, 20.0],
        ];
        assert!(!facing(&face(upside)));
    }

    #[test]
    fn eyes_measure_needs_a_big_enough_face() {
        let rgb = vec![128u8; 200 * 200 * 3];
        let small = Face {
            score: 0.9,
            bbox: [10.0, 10.0, 100.0, 100.0],
            landmarks: [[15.0, 15.0]; 5],
        };
        assert_eq!(eye_sharpness(&rgb, 200, 200, &[small]), None);
        let big = Face {
            bbox: [20.0, 20.0, 150.0, 150.0],
            landmarks: [
                [60.0, 70.0],
                [110.0, 70.0],
                [85.0, 100.0],
                [65.0, 120.0],
                [105.0, 120.0],
            ],
            ..small
        };
        assert_eq!(eye_sharpness(&rgb, 200, 200, &[big]), Some(0.0));
    }
}
