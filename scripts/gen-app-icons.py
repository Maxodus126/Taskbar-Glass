"""Regenerates every Taskbar Glass icon from the single brand logo.

Source: `design/brand/logo-source.png` (or `logo/Logo_taskbar glass.png`).
Outputs:
  src-tauri/icons/{16..512}x*.png, icon.ico, icon.png, Square*Logo.png, StoreLogo.png
  src-tauri/icons/themes/<id>/{32,128,256,512}x*.png + icon.ico
  public/app-icons/<id>.png and <id>-capsule.png

The dock's tray/window icon follows the theme, so every theme folder gets the same
brand mark now (the per-theme recolor of the Lucent era is gone).

Usage: python scripts/gen-app-icons.py   (needs Pillow)
"""

from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
CANVAS = 1024
THEMES = ["beige", "obsidian", "cobalt", "purple", "teal", "frost", "rose", "orange", "cerulean", "black"]
ICO_SIZES = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]


def load_source() -> Image.Image:
    for candidate in (ROOT / "design" / "brand" / "logo-source.png", ROOT / "logo" / "Logo_taskbar glass.png"):
        if candidate.is_file():
            im = Image.open(candidate).convert("RGBA")
            # Center-crop to a square so the mark is never stretched.
            w, h = im.size
            s = min(w, h)
            return im.crop(((w - s) // 2, (h - s) // 2, (w - s) // 2 + s, (h - s) // 2 + s))
    raise SystemExit("brand logo not found (design/brand/logo-source.png)")


def square(src: Image.Image, n: int) -> Image.Image:
    """The logo fitted into an `n`-px transparent square, 1 px breathing room."""
    inner = max(1, n - 2)
    im = src.resize((inner, inner), Image.LANCZOS)
    canvas = Image.new("RGBA", (n, n), (0, 0, 0, 0))
    canvas.paste(im, ((n - inner) // 2, (n - inner) // 2), im)
    return canvas


def write_ico(master: Image.Image, out: Path) -> None:
    out.parent.mkdir(parents=True, exist_ok=True)
    square(master, 256).save(out, format="ICO", sizes=ICO_SIZES)


def main() -> None:
    src = load_source()
    icons = ROOT / "src-tauri" / "icons"

    for n in (16, 24, 32, 48, 64, 71, 89, 107, 128, 142, 150, 256, 284, 310, 512):
        square(src, n).save(icons / f"{n}x{n}.png")
    square(src, 256).save(icons / "128x128@2x.png")
    square(src, 512).save(icons / "icon.png")
    square(src, 50).save(icons / "StoreLogo.png")
    for name, n in [
        ("Square30x30Logo", 30), ("Square44x44Logo", 44), ("Square71x71Logo", 71),
        ("Square89x89Logo", 89), ("Square107x107Logo", 107), ("Square142x142Logo", 142),
        ("Square150x150Logo", 150), ("Square284x284Logo", 284), ("Square310x310Logo", 310),
    ]:
        square(src, n).save(icons / f"{name}.png")
    write_ico(src, icons / "icon.ico")

    app_icons = ROOT / "public" / "app-icons"
    app_icons.mkdir(parents=True, exist_ok=True)
    for theme in THEMES:
        folder = icons / "themes" / theme
        for n in (32, 128, 256, 512):
            square(src, n).save(folder / f"{n}x{n}.png")
        write_ico(src, folder / "icon.ico")
        square(src, 256).save(app_icons / f"{theme}.png")
        square(src, 256).save(app_icons / f"{theme}-capsule.png")
        print("ok", theme)


if __name__ == "__main__":
    main()
