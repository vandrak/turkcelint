#!/usr/bin/env python3
"""turkcelint skill'ini ajan ortamlarının skill klasörlerine kopyalar. Yalnız standart kütüphane.

  python kur.py                       hedefleri ve yapılacak işi gösterir (kuru çalışma)
  python kur.py --yaz                 varsayılan hedefe (~/.agents/skills) kopyalar
  python kur.py --hedef claude|codex|gemini|opencode|cursor|agents --yaz   (virgülle birden çok)
  python kur.py --hedef agents,hermes,copilot --yaz
  python kur.py --hepsi --yaz         makinede klasörü bulunan bütün ortamlara kopyalar

~/.agents/skills ortak yoldur: Codex, Gemini CLI, OpenCode, Cursor, Amp, Goose, Qwen Code, Factory Droid,
Windsurf/Devin, Roo, Kilo ve Kiro CLI buradan okur. Ayrı klasör isteyenler aşağıdaki listede.
Hedefte eski bir kopya varsa önce ~/.turkcelint-yedek/ altına taşınır.
"""
import argparse
import pathlib
import shutil
import sys
import time

KAYNAK = pathlib.Path(__file__).resolve().parent / "skills" / "turkcelint"
EV = pathlib.Path.home()
YEDEK = EV / ".turkcelint-yedek"
HEDEFLER = {
    "agents": ".agents/skills",            # ortak yol
    "claude": ".claude/skills",            # Claude Code (eklenti yolu da var)
    "hermes": ".hermes/skills",            # Hermes ~/.agents/skills'i ancak external_dirs ile okur
    "copilot": ".copilot/skills",          # GitHub Copilot harness
    "cline": ".cline/skills",
    "antigravity": ".gemini/config/skills",
    "kiro": ".kiro/skills",                # Kiro IDE (CLI 3.7.1+ ~/.agents/skills'i de okur)
}


# Ortak yoldan okuyan araçların adları: --hedef codex ile --hedef agents aynı yere yazar.
TAKMA = {ad: "agents" for ad in ("codex", "gemini", "opencode", "cursor", "amp", "goose", "qwen", "droid", "windsurf", "roo", "kilo")}


def kopyala(hedef: pathlib.Path, yaz: bool) -> str:
    yer = hedef / "turkcelint"
    if not yaz:
        return f"kopyalanacak → {yer}" + (" (eski kopya yedeklenecek)" if yer.exists() else "")
    notu = ""
    if yer.exists():
        # Yedek skill klasörünün dışına alınır; içeride kalsa ortam onu ikinci bir skill sanar.
        yedek = YEDEK / f"{hedef.parent.name.lstrip('.')}-{time.strftime('%Y%m%d-%H%M%S')}"
        yedek.parent.mkdir(parents=True, exist_ok=True)
        shutil.move(str(yer), str(yedek))
        notu = f" (eski kopya: {yedek})"
    shutil.copytree(KAYNAK, yer, ignore=shutil.ignore_patterns("__pycache__", "*.egg-info"))
    return f"kopyalandı → {yer}{notu}"


def main(argv=None) -> int:
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--hedef", default="agents", help="virgülle ayrık: " + ",".join(HEDEFLER) + " | ortak yoldan okuyanlar: " + ",".join(TAKMA))
    p.add_argument("--hepsi", action="store_true", help="kök klasörü bu makinede bulunan bütün hedefler")
    p.add_argument("--yaz", action="store_true", help="gerçekten kopyala (yoksa yalnız gösterir)")
    a = p.parse_args(argv)
    sys.stdout.reconfigure(encoding="utf-8")
    if a.hepsi:
        adlar = [ad for ad, yol in HEDEFLER.items() if (EV / yol).parent.exists()]
    else:
        adlar = list(dict.fromkeys(TAKMA.get(ad, ad) for ad in a.hedef.split(",")))
    bilinmeyen = [ad for ad in adlar if ad not in HEDEFLER]
    if bilinmeyen:
        print("Bilinmeyen hedef: " + ", ".join(bilinmeyen), file=sys.stderr)
        return 2
    for ad in adlar:
        print(f"[{ad}] " + kopyala(EV / HEDEFLER[ad], a.yaz))
    if not a.yaz:
        print("\nKopyalamak için --yaz ekle.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
