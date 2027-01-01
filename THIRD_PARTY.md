# Third-party components

Cerno's own code is licensed under Apache-2.0 (see [LICENSE](./LICENSE)). It uses or embeds the following third-party work.

## Embedded in the binary

| Component | Use | License |
|---|---|---|
| [LAION improved aesthetic predictor](https://github.com/christophschuhmann/improved-aesthetic-predictor) (`sac+logos+ava1-l14-linearMSE.pth`) | Collapsed into one linear layer (`src/analysis/aesthetic_head.bin`, 768 weights + bias) by `tools/make_aesthetic_head.py` | Apache-2.0, © Christoph Schuhmann and contributors |
| [YuNet face detector](https://github.com/opencv/opencv_zoo/tree/main/models/face_detection_yunet) (`face_detection_yunet_2023mar.onnx`) | Finds faces and eyes for the eye-sharpness measure | MIT, © Shiqi Yu and contributors (OpenCV Zoo) |
| [Beat This!](https://github.com/CPJKU/beat_this) (`src/show/beat_this_small0.onnx`, exported from the authors' `small0` checkpoint by `tools/export_beat_model.py`) | Finds the beats and bars of the photo show's music | MIT, © 2024 Institute of Computational Perception, JKU Linz |
| Music: "Vaporware" (The Cynic Project), "Balance" (Komiku), "Apple Cider" (Zane Little Music), "Rhythm Garden" (congusbongus) | The photo show's own four pieces; pages and changes in [assets/music/README.md](assets/music/README.md) | CC0-1.0 |
| CLIP prompt vectors (`src/analysis/clip_prompts.bin`) | Text embeddings of 12 prompts for the zero-shot attributes, computed once by `tools/make_clip_prompts.py` with the [CLIP ViT-L/14](https://github.com/openai/CLIP) text model ([Xenova](https://huggingface.co/Xenova/clip-vit-large-patch14) ONNX export) | MIT (OpenAI CLIP) |
| [ONNX Runtime](https://github.com/microsoft/onnxruntime) via the [`ort`](https://github.com/pykeio/ort) crate | Runs all models | MIT |
| [Lucide](https://lucide.dev) icons: a subset of the icon font of `lucide-static` 0.460.0 (`assets/lucide/lucide-subset.ttf`, cut out by `tools/make_lucide_subset.py`) | The interface's icons | ISC, © Lucide Contributors, portions © Cole Bemis (Feather, MIT) – see [licenses/lucide.txt](licenses/lucide.txt) |
| egui's bundled fonts (`epaint_default_fonts`): Ubuntu-Light, Noto Emoji, emoji-icon-font, Hack | Fallback for characters the system font lacks, such as ★ | Ubuntu Font Licence 1.0, OFL-1.1, MIT, MIT + Bitstream Vera License – see [licenses/egui-fonts.txt](licenses/egui-fonts.txt) |
| [SDL_GameControllerDB](https://github.com/mdqinc/SDL_GameControllerDB): the platform's part of `gamecontrollerdb.txt`, built in by the [`gilrs`](https://gitlab.com/gilrs-project/gilrs) crate | Which button is which on gamepads | Zlib, © Sam Lantinga |
| Rust crates (egui, wgpu, gilrs, zune-jpeg, fast_image_resize, rusqlite/SQLite, …) | See `Cargo.lock` | Permissive: mostly MIT / Apache-2.0, some BSD, ISC, Zlib, BSL-1.0, MPL-2.0, Unicode-3.0, CDLA-Permissive-2.0 (certificate data); public domain (SQLite) |

## Shipped next to the binary

| Component | Use | License |
|---|---|---|
| [DirectML](https://github.com/microsoft/DirectML) (`DirectML.dll`, Windows) | GPU backend of ONNX Runtime | MIT |
| [libheif](https://github.com/strukturag/libheif) (`heif.dll`, Windows, `--features heic`) | HEIC/HEIF container | LGPL-3.0 |
| [libde265](https://github.com/strukturag/libde265) (`libde265.dll`, Windows, `--features heic`) | HEVC decoding | LGPL-3.0 |
| Microsoft Visual C++ runtime (`MSVCP140.dll`, `MSVCP140_1.dll`, `VCRUNTIME140.dll`, `VCRUNTIME140_1.dll`; Windows installer and portable zip) | C++ runtime of ONNX Runtime, libheif and libde265 | Microsoft Visual Studio license terms – "Distributable Code", copied from Visual Studio's redist folder |
| libheif, its libde265 plugin, libde265 and libsharpyuv of Ubuntu 24.04 (`usr/lib` in the AppImage) | HEIC decoding in the Linux AppImage | LGPL-3.0 (libheif, libde265), BSD-3-Clause (libsharpyuv) |
| [GStreamer](https://gstreamer.freedesktop.org/) 1.28.8 (official MSVC build): core, plugins base / good / bad / ugly, gst-libav; 29 plugins in `gstreamer-1.0\` and their libraries beside `cerno.exe` (Windows, `--features video`) | Video playback, the photo show's music and export | LGPL-2.0-or-later |
| [FFmpeg](https://ffmpeg.org/) libraries of that build (`avcodec`, `avformat`, `avutil`, `avfilter`, `swscale`, `swresample`) | Video and audio decoding, AAC encoding through gst-libav | LGPL-2.1-or-later (built without `--enable-gpl` / `--enable-nonfree`) |
| [ExifTool](https://exiftool.org/) (© Phil Harvey), official 64-bit Windows package: `exiftool.exe` (launcher, © Oliver Betz) and `exiftool_files\` with Strawberry Perl (Windows installer and portable zip) | Separate program, started to write the marks | ExifTool: the same terms as Perl (Artistic License or GPL); Strawberry Perl: its licences, in `exiftool_files\Licenses_Strawberry_Perl.zip`; launcher: CC0-1.0 |
| GLib, proxy-libintl, orc, libffi, PCRE2, zlib, bzip2, libvpx, dav1d, libogg, libvorbis, Opus, gst-plugins-rs (dav1d plugin) of that build | GStreamer's own dependencies; VP8/VP9, AV1, Vorbis and Opus decoding | LGPL-2.0-or-later (GLib, proxy-libintl), BSD (orc, PCRE2, libvpx, dav1d, libogg, libvorbis, Opus), MIT (libffi), zlib, bzip2, MIT / Apache-2.0 (gst-plugins-rs) |

On Windows the HEIC libraries are loaded at run time (vcpkg triplet `x64-windows`, `VCPKGRS_DYNAMIC=1`). `build.rs` copies `heif.dll`, `libde265.dll` and the `licenses/` folder next to `cerno.exe`. The folder contains the GPL-3.0 and LGPL-3.0 texts and [licenses/heic.txt](licenses/heic.txt), which names the versions and how to replace the DLLs. The GPL x265 encoder is not included (`libheif[core]`). HEVC is patent-encumbered; these terms cover copyright only.

On Windows, GStreamer comes from its official installer, unchanged; `packaging/windows/build.ps1` copies the plugins Cerno uses, the DLLs they import and their licence texts (`licenses/gstreamer/`) into the package. [licenses/gstreamer.txt](licenses/gstreamer.txt) names the version, the source of every part and how to replace the DLLs. On Linux, `--features video` links the system's GStreamer: the `.deb` depends on its plugin packages, and the AppImage bundles no GStreamer, GLib or FFmpeg – it uses the system's. H.264, H.265 and AAC are patent-encumbered; these terms cover copyright only.

On Windows, ExifTool is the official package, unchanged, in the version `src/tools.rs` pins; `packaging/windows/build.ps1` checks its size and SHA-256 and puts `exiftool.exe` and `exiftool_files\` beside `cerno.exe`. [licenses/exiftool.txt](licenses/exiftool.txt) names its parts, their licences and how to replace it. Without it (a build of your own) Cerno downloads the same package into its data folder when asked.

On Linux, `--features heic` links the system libheif. The `.deb` depends on the distribution's libheif and its libde265 plugin. The AppImage bundles them as separate shared libraries; `usr/share/doc/cerno/bundled-libraries.txt` inside it lists the Ubuntu package versions, whose source is in Ubuntu's archive.

## Model files in the models folder (not distributed with Cerno)

| Component | Use | License |
|---|---|---|
| CLIP ViT-L/14 vision model, ONNX export by [Xenova](https://huggingface.co/Xenova/clip-vit-large-patch14) of [OpenAI CLIP](https://github.com/openai/CLIP) | Image embeddings for the LAION score, the attributes and the personal taste model; downloaded once on request (1.2 GB) | MIT |
| [SigLIP so400m-patch14-384](https://huggingface.co/google/siglip-so400m-patch14-384) vision tower, extracted by `tools/extract_siglip_vision.py` from the [onnx-community](https://huggingface.co/onnx-community/siglip-so400m-patch14-384) export | Image embeddings for the V2.5 score; downloaded once on request (1.7 GB) | Apache-2.0 |
| [Aesthetic Predictor V2.5](https://github.com/discus0434/aesthetic-predictor-v2-5) head, collapsed by `tools/make_aesthetic_head.py` (`aesthetic-predictor-v2.5-head.bin`) | V2.5 aesthetics score; downloaded together with SigLIP (4.6 KB) | **AGPL-3.0**, © discus0434 |

The V2.5 head is deliberately kept out of the repository and the binary; Cerno reads it as a data file at runtime. CLIP comes from Hugging Face at a pinned commit. SigLIP and the V2.5 head come from the release [`models-1`](https://github.com/fly2nbc-oss/Cerno/releases/tag/models-1) of this repository, which carries the AGPL-3.0 and Apache-2.0 texts and a `NOTICE.md` with the sources, commits and conversion scripts. Cerno uses a downloaded file only when its size and SHA-256 match the values in `src/analysis/manifest.rs`.

## Used from the system

- **Segoe UI** (Windows) or DejaVu Sans / Noto Sans (Linux) as UI font – read from the system at start-up, not distributed. Characters none of Cerno's fonts has (Segoe UI or DejaVu / Noto, Lucide, egui's bundled fonts) are drawn with another installed system font that has them (egui's system font provider: DirectWrite on Windows, fontconfig on Linux) – also not distributed.
- **ExifTool** (Linux; © Phil Harvey, the same terms as Perl) – the distribution's package, called to write the marks; not distributed.
- **libudev** (Linux, LGPL-2.1-or-later) – part of the distribution's systemd (or eudev), linked to find gamepads; not distributed, the AppImage uses the system's too.
- **GStreamer** (Linux) – the distribution's GStreamer and its plugins play videos; not distributed.
