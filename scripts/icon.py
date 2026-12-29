from PIL import Image, ImageDraw
from pathlib import Path
root = Path(__file__).resolve().parents[1] / "assets"
shapes = [
    ("#f9f4de", [(16,33),(59,54),(59,105),(16,84)]),
    ("#b8e1ce", [(69,54),(112,33),(112,84),(69,105)]),
    ("#efb96a", [(38,32),(63,11),(90,32),(63,44)]),
]
svg = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128"><rect width="128" height="128" rx="29" fill="#155749"/>'
mark = Image.new("RGBA",(1024,1024))
draw = ImageDraw.Draw(mark)
draw.rounded_rectangle((0,0,1023,1023),232,"#155749")
for color, points in shapes:
    draw.polygon([(x*8,y*8) for x,y in points],color)
    svg += f'<polygon fill="{color}" points="' + " ".join(f"{x},{y}" for x,y in points) + '"/>'
(root/"mark.svg").write_text(svg+"</svg>",encoding="utf8")
mark.resize((128,128),Image.Resampling.LANCZOS).save(root/"mark.png")
mark.save(root/"lanqi.ico",sizes=[(n,n) for n in (16,24,32,48,64,128,256)])
