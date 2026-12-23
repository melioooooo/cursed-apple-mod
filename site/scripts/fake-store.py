"""A pretend GameBanana for the Store captures: made-up mods with our own placeholder pictures.
   python3 scripts/fake-store.py 8099 fr      (or --tiles out.png to look at the pictures)
Real Store captures show other people's work, so they are never published. The app only talks to
https://gamebanana.com: use a COPY of the debug binary with the two addresses in src/gamebanana.rs
replaced by http://127.0.0.1:8099/aaaaaaa/ and http://127.0.0.1:8099/bbbbbbbbb/ (same lengths),
inside a network namespace without internet.
The drawings (motifs.py) left the site with the pixel art. Bring them back outside the repo:
   git show 6e51509^:site/scripts/motifs.py > <tmp>/motifs.py   then run with PYTHONPATH=<tmp>"""
import io
import json
import sys
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

import motifs as M

KIND = {"skin": ("Skins", "#f29a2e"), "audio": ("Sounds", "#7bd84a"), "ui": ("HUD", "#c43ad8"), "qol": ("Quality of Life/Fixes", "#60cde3"),
        "model": ("Model Replacement", "#ff6f91"), "map": ("Maps", "#8f9bff"), "other": ("Other/Misc", "#cdbb98")}
MODS = [  # motif, kind, English name, French name, downloads
    (M.coat, "skin", "Rainy Night Coat", "Manteau de pluie", 18240), (M.crosshair, "ui", "Thin Crosshair", "Viseur fin", 15110),
    (M.hat, "model", "Round Hat", "Chapeau melon", 14790), (M.streets, "map", "Foggy Streets", "Rues dans le brouillard", 14505),
    (M.lantern, "other", "Warmer Lamps", "Lampes plus chaudes", 14310), (M.clock, "qol", "Clear Timers", "Minuteurs lisibles", 13020),
    (M.goggles, "skin", "Brass Goggles", "Lunettes en laiton", 12480), (M.bars, "ui", "Wider Health Bars", "Barres de vie larges", 11310),
    (M.rain, "model", "Paper Umbrella", "Parapluie en papier", 10240), (M.film, "other", "Old Film Grain", "Grain de vieux film", 4804),
    (M.radio, "skin", "Radio Backpack", "Sac à dos radio", 4417), (M.record, "qol", "Quieter Menu", "Menu plus discret", 3890),
    (M.streets, "map", "Wet Pavement", "Trottoirs mouillés", 3320), (M.hat, "skin", "Evening Hat", "Chapeau du soir", 2981),
    (M.clock, "ui", "Big Clock", "Grande horloge", 2644), (M.coat, "model", "Long Coat", "Long manteau", 2210),
]

LIB = [  # what the test player already has: motif, kind, English name, French name, on
    (M.coat, "skin", "Rainy Night Coat", "Manteau de pluie", 1), (M.radio, "audio", "Old Radio Voices", "Voix de radio", 1),
    (M.crosshair, "ui", "Thin Crosshair", "Viseur fin", 1), (M.clock, "qol", "Clear Timers", "Minuteurs lisibles", 1),
    (M.hat, "model", "Round Hat", "Chapeau melon", 0), (M.streets, "map", "Foggy Streets", "Rues dans le brouillard", 1),
    (M.film, "other", "Old Film Grain", "Grain de vieux film", 0), (M.goggles, "skin", "Brass Goggles", "Lunettes en laiton", 1),
    (M.record, "audio", "Quiet Footsteps", "Pas feutrés", 1), (M.bars, "ui", "Wider Health Bars", "Barres de vie larges", 1),
    (M.lantern, "other", "Warmer Lamps", "Lampes plus chaudes", 1), (M.rain, "skin", "Paper Umbrella", "Parapluie en papier", 0),
]


def record(i, fr, port):
    _, kind, en, name_fr, _ = MODS[i]
    now = int(time.time())
    return {"_idRow": 9000 + i, "_sModelName": "Mod", "_sName": name_fr if fr else en, "_aRootCategory": {"_sName": KIND[kind][0]}, "_aCategory": {"_sName": KIND[kind][0]},
            "_aSubmitter": {"_sName": "test"}, "_nLikeCount": 9, "_tsDateAdded": now - 9000000, "_tsDateUpdated": now - 86400 * (2 + i * 5),
            "_sInitialVisibility": "warn" if i == 11 else "show",
            "_aPreviewMedia": {"_aImages": [{"_sBaseUrl": f"http://127.0.0.1:{port}/t", "_sFile": f"{i}.png"}]}}


if sys.argv[1] == "--tiles":
    sheet = M.Image.new("RGB", (4 * 440, 4 * 248))
    for i, m in enumerate(MODS):
        sheet.paste(M.tile(m[0], KIND[m[1]][1], i), (i % 4 * 440, i // 4 * 248))
    sheet.save(sys.argv[2])
    sys.exit()
if sys.argv[1] == "--library":  # name, kind, on: for the profile shots.sh writes
    print(json.dumps([[m[3 if sys.argv[2] == "fr" else 2], m[1], bool(m[4])] for m in LIB]))
    sys.exit()
PORT, FR = int(sys.argv[1]), sys.argv[2] == "fr"


class Fake(BaseHTTPRequestHandler):
    def log_message(self, *a): pass

    def do_GET(self):
        kind, body = "application/json", {"_aRecords": []}
        if self.path[:3] in ("/t/", "/l/"):  # a tile of the Store, or of the library
            i = int(self.path[3:].split(".")[0])
            fn, k = (MODS if self.path[1] == "t" else LIB)[i][:2]
            out = io.BytesIO()
            M.tile(fn, KIND[k][1], i).save(out, "PNG")
            kind, body = "image/png", out.getvalue()
        elif "Item/Data" in self.path:
            body = [{"downloads": m[4]} for m in MODS]
        elif "idCategoryRow" in self.path:
            pass
        elif "Categories" in self.path:
            body = [{"_idRow": 500 + k, "_sName": n} for k, (n, _) in enumerate(KIND.values()) if n != "Sounds"]
        elif "Mod/Index" in self.path and "_nPage=1&" in self.path:
            body = {"_aMetadata": {"_nRecordCount": len(MODS)}, "_aRecords": [record(i, FR, PORT) for i in range(len(MODS))]}
        data = body if isinstance(body, bytes) else json.dumps(body).encode()
        self.send_response(200)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)


ThreadingHTTPServer(("127.0.0.1", PORT), Fake).serve_forever()
