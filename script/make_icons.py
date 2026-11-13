"""Génère le logo transparent et l'icône d'app à partir du logo source."""
import sys
from PIL import Image, ImageDraw, ImageFilter, ImageOps

src, out_logo, out_icon = sys.argv[1], sys.argv[2], sys.argv[3]
im = Image.open(src).convert("L")
mask = ImageOps.invert(im)                      # noir -> opaque
bbox = mask.point(lambda v: 255 if v > 40 else 0).getbbox()
mask = mask.crop(bbox)
w, h = mask.size
pad = int(max(w, h) * 0.04)
logo = Image.new("RGBA", (w + 2 * pad, h + 2 * pad), (0, 0, 0, 0))
logo.paste(Image.new("RGBA", mask.size, (0, 0, 0, 255)), (pad, pad), mask)
logo.save(out_logo)

S = 1024
icon = Image.new("RGBA", (S, S), (0, 0, 0, 0))
# carré arrondi macOS (marge 100px comme le gabarit Apple)
m, r = 100, 185
base = Image.new("RGBA", (S, S), (0, 0, 0, 0))
d = ImageDraw.Draw(base)
d.rounded_rectangle([m, m, S - m, S - m], r, fill=(0, 49, 83, 255))   # Prussian blue #003153
# léger dégradé vers le haut
grad = Image.linear_gradient("L").rotate(180).resize((S, S))
light = Image.new("RGBA", (S, S), (40, 90, 130, 255))
base = Image.composite(light, base, grad.point(lambda v: int(v * 0.35))).copy()
shape = Image.new("L", (S, S), 0)
ImageDraw.Draw(shape).rounded_rectangle([m, m, S - m, S - m], r, fill=255)
icon.paste(base, (0, 0), shape)
# étoile blanche
target = int((S - 2 * m) * 0.74)
scale = target / max(mask.size)
star = mask.resize((int(w * scale), int(h * scale)), Image.LANCZOS)
white = Image.new("RGBA", star.size, (250, 250, 247, 255))
ox, oy = (S - star.size[0]) // 2, (S - star.size[1]) // 2
icon.paste(white, (ox, oy), star)
icon.save(out_icon)
print("ok", logo.size)
