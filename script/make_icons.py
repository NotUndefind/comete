"""Dessine le logo de Void (anneau « éclipse ») et génère toutes les icônes.

Usage : python3 script/make_icons.py
Sorties : apps/desktop/ui/assets/logo.png (masque transparent) et
apps/desktop/src-tauri/icons/* (PNG + icon.icns via iconutil).
"""
import shutil
import subprocess
import tempfile
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
ICONS = ROOT / "apps/desktop/src-tauri/icons"
LOGO = ROOT / "apps/desktop/ui/assets/logo.png"
SS = 4  # suréchantillonnage pour des bords nets


def eclipse_mask(size: int) -> Image.Image:
    """Disque évidé par un disque décalé vers le haut-droite : un anneau plus épais en bas-gauche."""
    S = size * SS
    m = Image.new("L", (S, S), 0)
    d = ImageDraw.Draw(m)
    d.ellipse([0, 0, S - 1, S - 1], fill=255)
    r = S * 0.335                      # rayon du vide
    cx, cy = S * 0.56, S * 0.44        # décalé : effet éclipse
    d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=0)
    return m.resize((size, size), Image.LANCZOS)


def logo(path: Path, size: int = 256) -> None:
    mask = eclipse_mask(size)
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    img.paste(Image.new("RGBA", (size, size), (0, 0, 0, 255)), (0, 0), mask)
    img.save(path)


def app_icon(S: int = 1024) -> Image.Image:
    m, r = round(S * 0.0977), round(S * 0.18)          # gabarit macOS (marge 100/1024)
    top, bottom = (44, 98, 156), (9, 38, 66)           # bleu acier -> graphite bleuté
    grad = Image.linear_gradient("L").resize((S, S))   # 0 en haut, 255 en bas
    base = Image.composite(Image.new("RGBA", (S, S), bottom + (255,)),
                           Image.new("RGBA", (S, S), top + (255,)), grad)
    shape = Image.new("L", (S * SS, S * SS), 0)
    ImageDraw.Draw(shape).rounded_rectangle(
        [m * SS, m * SS, (S - m) * SS, (S - m) * SS], r * SS, fill=255)
    shape = shape.resize((S, S), Image.LANCZOS)
    icon = Image.new("RGBA", (S, S), (0, 0, 0, 0))
    icon.paste(base, (0, 0), shape)
    k = int((S - 2 * m) * 0.56)
    mark = eclipse_mask(k)
    o = (S - k) // 2
    icon.paste(Image.new("RGBA", (k, k), (246, 248, 251, 255)), (o, o), mark)
    return icon


def main() -> None:
    logo(LOGO)
    big = app_icon()
    big.save(ICONS / "icon-1024.png")
    for name, px in [("icon.png", 512), ("128x128@2x.png", 256), ("128x128.png", 128), ("32x32.png", 32)]:
        big.resize((px, px), Image.LANCZOS).save(ICONS / name)
    with tempfile.TemporaryDirectory() as tmp:
        iset = Path(tmp) / "icon.iconset"
        iset.mkdir()
        for px in (16, 32, 128, 256, 512):
            big.resize((px, px), Image.LANCZOS).save(iset / f"icon_{px}x{px}.png")
            big.resize((px * 2, px * 2), Image.LANCZOS).save(iset / f"icon_{px}x{px}@2x.png")
        subprocess.run(["iconutil", "-c", "icns", str(iset), "-o", str(ICONS / "icon.icns")], check=True)
    print("ok")


if __name__ == "__main__":
    if not shutil.which("iconutil"):
        raise SystemExit("iconutil introuvable (macOS requis)")
    main()
