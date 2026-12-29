"""Build tiny original format samples with the Python standard library."""
from pathlib import Path
from struct import pack, pack_into
from zipfile import ZipFile

root = Path(__file__).parent / "fixtures"
root.mkdir(exist_ok=True)
(root / "sample.txt").write_text("岚栖阅读\n" + "风过山谷，雾散林间。\n" * 160, encoding="utf-8")
with ZipFile(root / "sample.epub", "w") as z:
    z.writestr("mimetype", "application/epub+zip")
    z.writestr("META-INF/container.xml", """<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="book.opf" media-type="application/oebps-package+xml"/></rootfiles></container>""")
    z.writestr("book.opf", """<package version="3.0" xmlns="http://www.idpf.org/2007/opf" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">sample</dc:identifier><dc:title>Lanqi</dc:title><dc:language>zh</dc:language></metadata><manifest><item id="a" href="a.xhtml" media-type="application/xhtml+xml"/><item id="b" href="b.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="b"/><itemref idref="a"/></spine></package>""")
    z.writestr("mark.png", (root.parents[1]/"assets/mark.png").read_bytes())
    for key in "ab":
        art = '<img src="mark.png"/><h2>山峰</h2>' if key=="a" else ""
        z.writestr(key + ".xhtml", f'<html xmlns="http://www.w3.org/1999/xhtml"><head><title>sample</title></head><body><p>山林 {key}</p>{art}</body></html>')

body = "<html><body><p>Lanqi 晨雾</p></body></html>".encode()
header = bytearray(96)
header[:5] = b"Lanqi"
header[60:68] = b"BOOKMOBI"
record = bytearray(248)
pack_into(">HHIHHI", record, 0, 1, 0, len(body), 1, 4096, 0)
pack_into(">4sIIIII", record, 16, b"MOBI", 232, 2, 65001, 1, 6)
pack_into(">II", record, 84, 248, 5)
record.extend(b"Lanqi")
pack_into(">HIIII", header, 76, 2, 96, 0, 96 + len(record), 1)
(root / "sample.mobi").write_bytes(header + record + body)

pdf = bytearray(b"%PDF-1.4\n")
offsets = []
stream = "0.1 0.5 0.3 rg 20 20 100 100 re f BT /F1 18 Tf 20 238 Td (Lanqi Reader) Tj ET\n"
for i, obj in enumerate(["<</Type /Catalog /Pages 2 0 R /Outlines 6 0 R>>",
    "<</Type /Pages /Count 1 /Kids [3 0 R]>>",
    "<</Type /Page /Parent 2 0 R /MediaBox [0 0 200 300] /Resources <</Font <</F1 5 0 R>>>> /Contents 4 0 R>>",
    f"<</Length {len(stream)}>>\nstream\n{stream}endstream",
    "<</Type /Font /Subtype /Type1 /BaseFont /Helvetica>>",
    "<</Type /Outlines /First 7 0 R /Last 7 0 R /Count 1>>",
    "<</Title (Lanqi) /Parent 6 0 R /Dest [3 0 R /Fit]>>"], 1):
    offsets.append(len(pdf))
    pdf.extend(f"{i} 0 obj\n{obj}\nendobj\n".encode())
start = len(pdf)
pdf.extend(b"xref\n0 8\n0000000000 65535 f \n")
for off in offsets:
    pdf.extend(f"{off:010} 00000 n \n".encode())
pdf.extend(f"trailer\n<</Size 8 /Root 1 0 R>>\nstartxref\n{start}\n%%EOF\n".encode())
(root / "sample.pdf").write_bytes(pdf)

# Minimal KF8 main flow with a separate CSS stream and FDST record.
css = b"body {color:red}"
pack_into(">I",record,36,8)
pack_into(">I",record,192,2)
pack_into(">I",record,4,len(body)+len(css))
header.extend(bytes(8))
pack_into(">HIIIIII",header,76,3,104,0,104+len(record),1,104+len(record)+len(body)+len(css),2)
fdst = pack(">4sIIIIII",b"FDST",12,2,0,len(body),len(body),len(body)+len(css))
(root/"sample.azw3").write_bytes(header+record+body+css+fdst)
