import json
import pathlib
import subprocess
import sys
import tempfile
import unittest

import olc

BETIK = pathlib.Path(__file__).resolve().parents[1] / "skills" / "turkcelint" / "scripts" / "turkcelint.py"
from turkcelint import denetle  # noqa: E402  (yolu olc ekler)


class Kilit(unittest.TestCase):
    def turler(self, kaynak, cikti):
        return [f["tür"] for f in denetle(kaynak, cikti)["farklar"]]

    def test_ayni_metin_gecer(self):
        self.assertEqual(self.turler("Ücret 5 TL değil.", "Ücret 5 TL değil."), [])

    def test_sayi_url_kod_olumsuzluk(self):
        self.assertIn("sayı/birim", self.turler("3 gün", "4 gün"))
        self.assertIn("url", self.turler("bkz. https://example.com/a", "bkz. https://example.com/b"))
        self.assertIn("kod", self.turler("`ls -a` yazın", "`ls` yazın"))
        self.assertIn("olumsuzluk", self.turler("Silinmez.", "Silinir."))

    def test_uzunluk_tek_basina_engellemez(self):
        r = denetle("Evet.", "Evet, bunu böyle yapacağız arkadaşlar.")
        self.assertTrue(r["geçti"])
        self.assertTrue(r["uyarılar"])

    def test_cikis_kodlari(self):
        with tempfile.TemporaryDirectory() as d:
            a, b = pathlib.Path(d, "a.txt"), pathlib.Path(d, "b.txt")
            a.write_text("5 gün", encoding="utf-8-sig")
            b.write_text("6 gün", encoding="utf-8")
            calistir = lambda *x: subprocess.run([sys.executable, str(BETIK), *x], capture_output=True)
            self.assertEqual(calistir(str(a), str(a)).returncode, 0)
            r = calistir(str(a), str(b), "--json")
            self.assertEqual(r.returncode, 1)
            self.assertFalse(json.loads(r.stdout.decode("utf-8"))["geçti"])
            self.assertEqual(calistir(str(a), str(pathlib.Path(d, "yok.txt"))).returncode, 2)
            self.assertEqual(calistir().returncode, 2)


class Oranlar(unittest.TestCase):
    def test_vaka_sayisi_ve_esikler(self):
        n, sonuc = olc.olc()
        self.assertGreaterEqual(n, 100)
        ayni = sum(k["ayni"] for k in sonuc.values())
        degisik = sum(k["degisik"] for k in sonuc.values())
        self.assertLessEqual(sum(k["yanlis_alarm"] for k in sonuc.values()) / ayni, 0.10)
        self.assertLessEqual(sum(k["kacan"] for k in sonuc.values()) / degisik, 0.05)


if __name__ == "__main__":
    unittest.main()
