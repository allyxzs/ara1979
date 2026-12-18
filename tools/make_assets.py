#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (PIL, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACC = (248, 113, 113)
BG, PANEL, LINE, TXT, MUT = (11,15,23), (22,32,47), (38,52,76), (232,237,245), (159,176,199)
TITLE = 'Apple and Orchard Notebook'
SUB = 'Variety, storage and use — the orchard notebook that keeps apples crisp.'
STATS = [('Storage (weeks)', 9), ('Apples (est.)', 28), ('Check every (days)', 7), ('Sweetness', '5/5')]
N = 1979

def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    for base in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/"):
        p = base + name
        if os.path.exists(p):
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()

def motif(d, cx, cy, s, phase=0.0):
    d.rectangle([cx-210*s, cy-96*s, cx+210*s, cy+96*s], fill=(13,26,18))
    d.ellipse([cx+150*s, cy-126*s, cx+190*s, cy-86*s], fill=(253,230,138))
    for r in range(4):
        y = cy+(-64+r*44)*s; rad = (15+r*7)*s
        for c in range(7):
            x = cx+(-172+c*56+(r % 2)*16)*s
            sway = 2*math.sin(phase+r+c)
            d.line([x, y+rad, x, y+rad+18*s], fill=(74,53,32), width=max(2, int(4*s)))
            d.ellipse([x-rad+sway, y-rad, x+rad+sway, y+rad], fill=(20,83,45), outline=(34,197,94), width=2)
            for dx, dy in [(-0.4, 0.1), (0.45, -0.2), (0.05, 0.5)]:
                d.ellipse([x+(dx*rad)-4*s+sway, y+(dy*rad)-4*s, x+(dx*rad)+4*s+sway, y+(dy*rad)+4*s], fill=ACC)

def frame(wpx, hpx, phase=0.0, full=True):
    img = Image.new("RGB", (wpx, hpx), BG)
    d = ImageDraw.Draw(img)
    for i in range(160):
        d.line([(wpx-i*3, 0), (wpx, i*2)], fill=tuple(int(BG[c]+(ACC[c]-BG[c])*0.10*(1-i/160)) for c in range(3)))
    d.text((48, 40), f"ara{N}", font=font(30, True), fill=ACC)
    d.text((48, 82), TITLE, font=font(44 if full else 34, True), fill=TXT)
    d.text((48, 140 if full else 128), SUB[:74], font=font(21), fill=MUT)
    for i, lab in enumerate(("EN", "PT", "ES")):
        x = wpx-250+i*66
        d.rounded_rectangle([x, 44, x+56, 84], radius=20, fill=ACC if i == 0 else PANEL, outline=LINE)
        d.text((x+14, 54), lab, font=font(19, True), fill=BG if i == 0 else MUT)
    motif(d, wpx//2, int(hpx*0.52), 1.45 if full else 1.05, phase)
    if full:
        cw = (wpx-96-3*16)//4
        for i, (lab, val) in enumerate(STATS[:4]):
            x = 48+i*(cw+16); y = hpx-168
            d.rounded_rectangle([x, y, x+cw, y+118], radius=18, fill=PANEL, outline=LINE, width=2)
            d.text((x+20, y+18), str(val), font=font(38, True), fill=ACC)
            d.text((x+20, y+72), lab.upper()[:26], font=font(16, True), fill=MUT)
    return img

def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1280, 800).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(800, 500, phase=i*0.45, full=False) for i in range(14)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=110, loop=0)
    print("assets ok")

if __name__ == "__main__":
    main()
