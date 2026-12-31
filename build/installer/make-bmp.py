"""Export installer bitmap assets to BMP (24-bit RGB) for electron-builder / NSIS.

Inputs  : build/installer/{sidebar,header,splash}.png  (rendered from the HTML sources)
Outputs : build/installerSidebar.bmp   164x314  welcome/finish left sidebar
          build/uninstallerSidebar.bmp 164x314  uninstall wizard sidebar
          build/installerHeader.bmp    150x57   interior wizard header strip
          build/splash.bmp             520x340  portable edition launch splash
"""
from pathlib import Path
from PIL import Image

BUILD = Path(__file__).resolve().parent.parent
SRC = BUILD / "installer"

JOBS = [
    ("sidebar.png",   "installerSidebar.bmp",   (164, 314)),
    ("sidebar.png",   "uninstallerSidebar.bmp", (164, 314)),
    ("header.png",     "installerHeader.bmp",    (150, 57)),
    ("splash.png",    "splash.bmp",             (520, 340)),
    ("bg/bg-02-progress.png", "installerProgressBg.bmp", (1280, 720)),
]

for src_name, out_name, size in JOBS:
    im = Image.open(SRC / src_name).convert("RGB")
    if im.size != size:
        im = im.resize(size, Image.LANCZOS)
    im.save(BUILD / out_name, "BMP")
    print(f"{out_name}: {im.size} RGB -> {BUILD / out_name}")
