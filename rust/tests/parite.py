#!/usr/bin/env python3
"""Python turkcelint.py ile Rust turkcelint-rs arasında differential parite + soğuk açılış ölçümü."""
import importlib.util
import json
import pathlib
import statistics
import subprocess
import sys
import tempfile
import time

KOK = pathlib.Path(__file__).resolve().parents[2]
PY = KOK / "skills" / "turkcelint" / "scripts" / "turkcelint.py"
RS = pathlib.Path(__file__).resolve().parents[1] / "target" / "release" / ("turkcelint-rs.exe" if sys.platform == "win32" else "turkcelint-rs")
sys.path.insert(0, str(PY.parent))
spec = importlib.util.spec_from_file_location("turkcelint", PY)
mod = importlib.util.module_from_spec(spec)
spec.loader.exec_module(mod)

KILIT = [
    ("Ücret 5 TL değil.", "Ücret 5 TL değil."),
    ("3 gün", "4 gün"),
    ("bkz. https://example.com/a", "bkz. https://example.com/b"),
    ("`ls -a` yazın", "`ls` yazın"),
    ("Silinmez.", "Silinir."),
    ("Evet.", "Evet, bunu böyle yapacağız arkadaşlar."),
    ("Ücret 500 TL.", "Ücret ₺500."),
    ("Bütçe 1,5 milyon lira.", "Bütçe 1.500.000 TL."),
    ("Ücret 500 TL.", "Ücret $500."),
    ("5 bin kişi", "5 milyon kişi"),
    ('Slogan "hızlı ve ucuz" idi.', "Slogan “hızlı ve ucuz” idi."),
    ('Slogan "hızlı ve ucuz" idi.', 'Slogan "hızlı ve ucuz değil" idi.'),
    ("Onay almadan başlayın.", "Onay alıp başlayın."),
    ("Onay almadan başlamayın.", "Onay olmadan başlamayın."),
    ("Pazar hariç açığız.", "Açığız."),
]


def vakalar():
    satirlar = [s for s in (KOK / "tests" / "vakalar.txt").read_text(encoding="utf-8").splitlines()
                if s and not s.startswith("#")]
    out = []
    for s in satirlar:
        _, k, c = s.split("|")
        out.append((k, c))
    return out


def main():
    if not RS.exists():
        print("Rust ikilisi yok:", RS)
        return 2
    vakalar_list = KILIT + vakalar()
    uyusmaz = 0
    with tempfile.TemporaryDirectory() as d:
        kd = pathlib.Path(d, "k.txt")
        cd = pathlib.Path(d, "c.txt")
        for i, (k, c) in enumerate(vakalar_list):
            py = mod.denetle(k, c)
            kd.write_text(k, encoding="utf-8")
            cd.write_text(c, encoding="utf-8")
            r = subprocess.run([str(RS), str(kd), str(cd), "--json"], capture_output=True)
            try:
                rs = json.loads(r.stdout.decode("utf-8"))
            except Exception as h:
                print(f"[{i}] Rust JSON bozuk: {h} | {r.stdout!r} | {r.stderr!r}")
                uyusmaz += 1
                continue
            if rs != py:
                uyusmaz += 1
                print(f"[{i}] FARK: {k!r} -> {c!r}\n  py={json.dumps(py, ensure_ascii=False)}\n  rs={json.dumps(rs, ensure_ascii=False)}")
            # CLI metin çıktısı ve exit code paritesi
            pk = pathlib.Path(d, "pk.txt"); pc = pathlib.Path(d, "pc.txt")
            pk.write_text(k, encoding="utf-8"); pc.write_text(c, encoding="utf-8")
            rp = subprocess.run([sys.executable, str(PY), str(pk), str(pc)], capture_output=True)
            rr = subprocess.run([str(RS), str(pk), str(pc)], capture_output=True)
            if rp.returncode != rr.returncode or rp.stdout != rr.stdout:
                uyusmaz += 1
                print(f"[{i}] CLI FARK: rc py={rp.returncode} rs={rr.returncode}\n py={rp.stdout!r}\n rs={rr.stdout!r}")
    print(f"vaka: {len(vakalar_list)}, uyuşmazlık: {uyusmaz}, parite: %{100*(len(vakalar_list)-uyusmaz)/len(vakalar_list):.1f}")
    # soğuk açılış: örnek dosyalar
    ek = KOK / "examples"
    ka, ca = ek / "kaynak.txt", ek / "cikti.txt"
    def sure(cmd, n=30):
        ts = []
        for _ in range(n):
            t0 = time.perf_counter()
            subprocess.run(cmd, capture_output=True)
            ts.append((time.perf_counter() - t0) * 1000)
        return statistics.median(ts), min(ts)
    py_med, py_min = sure([sys.executable, str(PY), str(ka), str(ca), "--json"])
    rs_med, rs_min = sure([str(RS), str(ka), str(ca), "--json"])
    print(f"soğuk açılış (30 çalıştırma): Python medyan {py_med:.1f} ms (min {py_min:.1f}) | Rust medyan {rs_med:.1f} ms (min {rs_min:.1f}) | hızlanma {py_med/rs_med:.1f}x")
    return 0 if uyusmaz == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
