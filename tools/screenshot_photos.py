"""Builds the photo folder for Cerno's README screenshot from public-domain photos.

Every photo is CC0 on Wikimedia Commons (category "Images from Unsplash"), pinned below by
URL, size and SHA-1, so the screenshot can be retaken on the same pictures at any time and
shows nobody's private photos. Downloads go into a cache (kept between runs, checked again
each time); the folder itself gets copies named like a camera's (DSC_0201.jpg …):

  * the dog in the grass three times in a row – a series and two exact duplicates;
  * four portraits with clear faces (faces grid, eye sharpness), landscapes, a city,
    a photo in portrait format;
  * with ExifTool (on PATH or --exiftool) every copy gets a capture time a quarter of an
    hour after the one before (the dog's copies one second apart), a sample camera and lens;
    the downloaded originals in the cache stay untouched.

CREDITS.txt in the folder names each photo, its author and its Commons page.

    python tools/screenshot_photos.py <empty or new folder> [--cache DIR] [--exiftool PATH]

Never point it at a folder with real photos: it only writes into an empty or new folder.
Open the result with CERNO_DATA_DIR set to a temporary folder, as every smoke test does.
"""

import argparse
import hashlib
import os
import shutil
import subprocess
import sys
import tempfile
import urllib.parse
import urllib.request
from datetime import datetime, timedelta
from pathlib import Path

USER_AGENT = "Cerno-screenshot-tool/1.0 (https://github.com/fly2nbc-oss/Cerno)"
COMMONS = "https://commons.wikimedia.org/wiki/File:"

# (Commons file name, upload path under /wikipedia/commons/, bytes, SHA-1, author)
PHOTOS = [
    ("Lake Bohinj 2015.jpg", "4/45/Lake_Bohinj_2015.jpg", 12317161,
     "9fb3f6acc4e33e431e8d338ab8fcc2b4e87756c2", "Aleš Krivec"),
    ("Marmolada, Italy.jpg", "6/63/Marmolada%2C_Italy.jpg", 3396302,
     "d557c8ec714758c85a11a65500841762da3af891", "Marco Bonomo"),
    ("Clouds over the Caucasus Mountains (Unsplash).jpg",
     "d/d5/Clouds_over_the_Caucasus_Mountains_%28Unsplash%29.jpg", 9023534,
     "cf2511b267f61725442a3245781603ec338f8dbe", "Sylwia Bartyzel"),
    ("Earnest dog in the grass (Unsplash).jpg",
     "9/9e/Earnest_dog_in_the_grass_%28Unsplash%29.jpg", 10405385,
     "45908c112fd934c584ef8803a2cbdbc3e3d482d6", "Rodion Kutsaev"),
    ("Smiling woman (Unsplash).jpg", "c/cf/Smiling_woman_%28Unsplash%29.jpg", 1606627,
     "62702a29ef8a66ef733fa98c01ab4ca433dbcb4f", "Allef Vinicius"),
    ("Old woman sitting and smiling (Unsplash).jpg",
     "1/19/Old_woman_sitting_and_smiling_%28Unsplash%29.jpg", 1228142,
     "fd1355f78336674490e7aa3b364a08c9ad9c8acd", "Aman Bhargava"),
    ("Smiling woman by a window (Unsplash NoRsyXmHGpI).jpg",
     "c/cd/Smiling_woman_by_a_window_%28Unsplash_NoRsyXmHGpI%29.jpg", 9393406,
     "fd598a78382a9111132d6d7ddd7dffb0d99ec05d", "Brooke Cagle"),
    ("Brewer Street photographer (Unsplash HiO3MRgXJt4).jpg",
     "e/e2/Brewer_Street_photographer_%28Unsplash_HiO3MRgXJt4%29.jpg", 12429056,
     "7a9de6c247983bdf39ed9845bf3e02091e82f856", "Imani Clovis"),
    ("Lofoten, Norway (Unsplash).jpg", "8/86/Lofoten%2C_Norway_%28Unsplash%29.jpg", 9905230,
     "b996e2a6c909c8b9cd672df044c2abd7a24a65a3", "Johannes Groll"),
    ("Fog descending on a pine forest (Unsplash).jpg",
     "3/31/Fog_descending_on_a_pine_forest_%28Unsplash%29.jpg", 1446984,
     "b5cfe861dad8ea7918f31f49b233720ccfa1c88a", "Pacific Austin"),
    ("Bohinj-47316.jpg", "a/ab/Bohinj-47316.jpg", 687181,
     "a154c582aedc667950bab95b5c1912283b794244", "Splintah"),
    ("Dog in a snowy forest (Unsplash).jpg", "5/54/Dog_in_a_snowy_forest_%28Unsplash%29.jpg",
     9747715, "db29157af09a59c5429d0cdc9fcd95dd37067629", "Cam Adams"),
    ("Cat and street art (Unsplash).jpg", "3/32/Cat_and_street_art_%28Unsplash%29.jpg",
     12355544, "4024f3527ad884f8a444d24d0cb075d6e633ed19", "Dan Gold"),
    ("Woman walking on a sand beach (Unsplash).jpg",
     "9/9d/Woman_walking_on_a_sand_beach_%28Unsplash%29.jpg", 8970868,
     "83ffc3482db3f398ee3d3d0c0a62ae8d27deefdb", "Nadia Jamnik"),
    ("Colorful Asian street market (Unsplash).jpg",
     "8/8e/Colorful_Asian_street_market_%28Unsplash%29.jpg", 19444846,
     "bc2d8466d021168aa8518ae7a409fefb6229161c", "Steven Wei"),
    ("CN Tower, Toronto, Canada (Unsplash DJ kOgH5u0o).jpg",
     "4/43/CN_Tower%2C_Toronto%2C_Canada_%28Unsplash_DJ_kOgH5u0o%29.jpg", 9482952,
     "9db371d904f98d4c2dab528b26c9d58ef9ba7483", "Scott Webb"),
]
# The photo that becomes a series of this many exact copies.
SERIES = ("Earnest dog in the grass (Unsplash).jpg", 3)
FIRST_NUMBER = 201
START = datetime(2026, 9, 20, 9, 0, 0)
STEP = timedelta(minutes=15)


def sha1_of(path: Path) -> str:
    digest = hashlib.sha1()
    with path.open("rb") as file:
        for block in iter(lambda: file.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def fetch(name: str, upload: str, size: int, sha1: str, cache: Path) -> Path:
    """The photo in the cache, downloaded when missing or wrong; checked by size and SHA-1."""
    target = cache / name
    if target.is_file() and target.stat().st_size == size and sha1_of(target) == sha1:
        return target
    url = "https://upload.wikimedia.org/wikipedia/commons/" + upload
    print(f"downloading {name} ({size / 1e6:.1f} MB)")
    part = target.with_name(target.name + ".part")
    request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(request, timeout=60) as response, part.open("wb") as out:
        shutil.copyfileobj(response, out, 1 << 20)
    got = part.stat().st_size, sha1_of(part)
    if got != (size, sha1):
        part.unlink()
        sys.exit(f"{name}: got {got[0]} bytes, SHA-1 {got[1]} – expected {size}, {sha1}")
    part.replace(target)
    return target


def find_exiftool(given: str | None) -> str | None:
    if given:
        return given
    return shutil.which("exiftool")


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("folder", type=Path, help="empty or new folder for the copies")
    parser.add_argument("--cache", type=Path,
                        default=Path(tempfile.gettempdir()) / "cerno-screenshot-photos")
    parser.add_argument("--exiftool", help="ExifTool to set capture times and camera")
    args = parser.parse_args()

    folder: Path = args.folder.resolve()
    if folder.exists() and any(folder.iterdir()):
        sys.exit(f"{folder} is not empty – give an empty or new folder")
    folder.mkdir(parents=True, exist_ok=True)
    args.cache.mkdir(parents=True, exist_ok=True)

    copies: list[tuple[Path, datetime]] = []
    number, taken = FIRST_NUMBER, START
    for name, upload, size, sha1, _author in PHOTOS:
        source = fetch(name, upload, size, sha1, args.cache)
        count = SERIES[1] if name == SERIES[0] else 1
        for i in range(count):
            copy = folder / f"DSC_{number:04d}.jpg"
            shutil.copyfile(source, copy)
            copies.append((copy, taken + timedelta(seconds=i)))
            number += 1
        taken += STEP

    credits = ["Sample photos for Cerno's screenshot. All CC0 (public domain),",
               "from the category \"Images from Unsplash\" on Wikimedia Commons.", ""]
    for name, _upload, _size, _sha1, author in PHOTOS:
        page = COMMONS + urllib.parse.quote(name.replace(" ", "_"))
        credits.append(f"{name} – {author} – {page}")
    (folder / "CREDITS.txt").write_text("\n".join(credits) + "\n", encoding="utf-8")

    exiftool = find_exiftool(args.exiftool)
    if exiftool is None:
        print("no ExifTool: the copies keep the originals' metadata (no series, no camera)")
    else:
        for copy, when in copies:
            subprocess.run(
                [exiftool, "-q", "-m", "-overwrite_original", "-charset", "filename=UTF8",
                 f"-DateTimeOriginal={when:%Y:%m:%d %H:%M:%S}",
                 f"-CreateDate={when:%Y:%m:%d %H:%M:%S}",
                 "-Make=Sample", "-Model=Sample Camera S1",
                 "-LensModel=Sample Zoom 24-85mm", "-SerialNumber=", str(copy)],
                check=True,
            )
    print(f"{len(copies)} photos in {folder}")
    if os.environ.get("CERNO_DATA_DIR") is None:
        print("open it with CERNO_DATA_DIR set to a temporary folder")


if __name__ == "__main__":
    main()
