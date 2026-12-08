#!/usr/bin/env python3
"""Vakalardan yanlış alarm ve kaçırma oranını ölçer. --goster KUME: o kümenin hatalarını basar."""
import pathlib
import sys

KOK = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(KOK.parent / "skills" / "turkcelint" / "scripts"))
from turkcelint import denetle  # noqa: E402


def olc():
    satirlar = [s for s in (KOK / "vakalar.txt").read_text(encoding="utf-8").splitlines()
                if s and not s.startswith("#")]
    sonuc = {k: {"ayni": 0, "yanlis_alarm": 0, "degisik": 0, "kacan": 0, "hatalar": []}
             for k in ("ayar", "ayrilmis")}
    for i, satir in enumerate(satirlar):
        etiket, kaynak, cikti = satir.split("|")
        k = sonuc["ayar" if i % 4 < 2 else "ayrilmis"]  # çiftler birlikte kalsın
        r = denetle(kaynak, cikti)
        if etiket.startswith("="):
            k["ayni"] += 1
            hata = not r["geçti"]
            k["yanlis_alarm"] += hata
        else:
            k["degisik"] += 1
            hata = r["geçti"]
            k["kacan"] += hata
        if hata:
            k["hatalar"].append(f"{etiket} {kaynak} -> {cikti} {[f['tür'] for f in r['farklar']]}")
    return len(satirlar), sonuc


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    n, sonuc = olc()
    print(f"vaka: {n}")
    for ad, k in sonuc.items():
        print(f"{ad}: yanlış alarm {k['yanlis_alarm']}/{k['ayni']}, kaçan {k['kacan']}/{k['degisik']}")
    if "--goster" in sys.argv:
        print("\n".join(sonuc[sys.argv[sys.argv.index('--goster') + 1]]["hatalar"]))
