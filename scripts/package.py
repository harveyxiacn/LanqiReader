"""Assemble the Windows portable distribution. Run after cargo build --release."""
from pathlib import Path
from hashlib import sha256
import json, shutil, subprocess, zipfile
root = Path(__file__).resolve().parents[1]
metadata = json.loads(subprocess.check_output(["cargo","metadata","--locked","--offline","--format-version","1","--filter-platform","x86_64-pc-windows-msvc"],cwd=root))
packages = metadata["packages"]
version = next(p["version"] for p in packages if p["name"]=="lanqi-reader")
folder = root / "target" / f"LanqiReader-{version}-windows-x64"
folder.mkdir(exist_ok=True)
shutil.copyfile(root/"target/release/lanqi-reader.exe",folder/"LanqiReader.exe")
for name in ["README.md","LICENSE"]:
    shutil.copyfile(root/name,folder/name)
(folder/"portable.flag").write_text("Data/reading.json\n",encoding="utf8")
shutil.copyfile(root/"scripts/Install-CurrentUser.ps1",folder/"Install-CurrentUser.ps1")
notices = ["Lanqi Reader source: https://github.com/harveyxiacn/LanqiReader/tree/v"+version]

for p in sorted(packages,key=lambda p:p["name"]):
    if not p["source"]:continue
    path=Path(p["manifest_path"]).parent
    notices.append(f'{p["name"]} {p["version"]} | {p["license"]} | https://crates.io/crates/{p["name"]}/{p["version"]}')
    files = [x for x in path.iterdir() if x.is_file() and x.name.lower().startswith(("license","copying","notice","copyright","unlicense"))]
    if not files:
        notices.append("Authors: "+", ".join(p["authors"]))
        if p["name"]=="kamadak-exif":
            notices.append((path/"src/lib.rs").read_text(encoding="utf8").split("\n\n")[0])
        if p["name"].startswith("iced_"):
            notices.append("See iced MIT license above.")

    for f in sorted(files):
        notices.append(f.read_text(encoding="utf8",errors="replace"))
(folder/"THIRD-PARTY-NOTICES.txt").write_text("\n\n".join(notices),encoding="utf8")
archive=Path(str(folder)+".zip")
with zipfile.ZipFile(archive,"w",zipfile.ZIP_DEFLATED,compresslevel=9) as z:
    for name in ["Install-CurrentUser.ps1","LanqiReader.exe","portable.flag","README.md","LICENSE","THIRD-PARTY-NOTICES.txt"]:
        z.write(folder/name,folder.name+"/"+name)
with zipfile.ZipFile(archive) as z:
    assert z.testzip() is None
digest=sha256(archive.read_bytes()).hexdigest()
Path(str(archive)+".sha256").write_text(digest+"  "+archive.name+"\n",encoding="ascii")
print(archive,digest)
