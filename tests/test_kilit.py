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


class YeniKurallar(unittest.TestCase):
    def turler(self, kaynak, cikti):
        return [f["tür"] for f in denetle(kaynak, cikti)["farklar"]]

    def test_para_simgesi_ve_carpan(self):
        self.assertEqual(self.turler("Ücret 500 TL.", "Ücret ₺500."), [])
        self.assertEqual(self.turler("Bütçe 1,5 milyon lira.", "Bütçe 1.500.000 TL."), [])
        self.assertIn("sayı/birim", self.turler("Ücret 500 TL.", "Ücret $500."))
        self.assertIn("sayı/birim", self.turler("5 bin kişi", "5 milyon kişi"))

    def test_alinti_korunur(self):
        self.assertEqual(self.turler('Slogan "hızlı ve ucuz" idi.', "Slogan “hızlı ve ucuz” idi."), [])
        self.assertIn("alıntı", self.turler('Slogan "hızlı ve ucuz" idi.', 'Slogan "hızlı ve ucuz değil" idi.'))

    def test_olumsuzluk_ve_istisna(self):
        self.assertIn("olumsuzluk", self.turler("Onay almadan başlayın.", "Onay alıp başlayın."))
        self.assertEqual(self.turler("Onay almadan başlamayın.", "Onay olmadan başlamayın."), [])
        self.assertIn("istisna", self.turler("Pazar hariç açığız.", "Açığız."))

    def test_surum(self):
        r = subprocess.run([sys.executable, str(BETIK), "--version"], capture_output=True)
        self.assertEqual(r.returncode, 0)
        self.assertIn(b"turkcelint 0.", r.stdout)


class Toplu(unittest.TestCase):
    def calistir(self, *x, cwd=None):
        return subprocess.run([sys.executable, str(BETIK), *x], capture_output=True, cwd=cwd)

    def test_dizin_modu(self):
        with tempfile.TemporaryDirectory() as d:
            k, c = pathlib.Path(d, "k"), pathlib.Path(d, "c")
            for yol in (k, c):
                (yol / "alt").mkdir(parents=True)
            (k / "a.md").write_text("Süre 5 gün.", encoding="utf-8")
            (c / "a.md").write_text("Süre 5 gün.", encoding="utf-8")
            (k / "alt" / "b.txt").write_text("Süre 5 gün.", encoding="utf-8")
            self.assertEqual(self.calistir(str(k), str(c)).returncode, 1)  # b.txt eksik
            (c / "alt" / "b.txt").write_text("Süre 6 gün.", encoding="utf-8")
            r = self.calistir(str(k), str(c), "--json")
            self.assertEqual(r.returncode, 1)
            veri = json.loads(r.stdout.decode("utf-8"))
            self.assertTrue(veri["dosyalar"]["a.md"]["geçti"])
            self.assertFalse(veri["dosyalar"][str(pathlib.Path("alt", "b.txt"))]["geçti"])
            (c / "alt" / "b.txt").write_text("Süre 5 gün.", encoding="utf-8")
            self.assertEqual(self.calistir(str(k), str(c)).returncode, 0)

    def test_git_modu(self):
        with tempfile.TemporaryDirectory() as d:
            git = lambda *x: subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.com", *x],
                                            cwd=d, capture_output=True, check=True)
            try:
                git("init", "-q")
            except (OSError, subprocess.CalledProcessError):
                self.skipTest("git yok")
            dosya = pathlib.Path(d, "not.md")
            dosya.write_text("Başvuru 10 gün içinde yapılır.", encoding="utf-8")
            git("add", "not.md")
            git("commit", "-q", "-m", "ilk")
            self.assertEqual(self.calistir("--git", "not.md", cwd=d).returncode, 0)
            dosya.write_text("Başvuru 20 gün içinde yapılır.", encoding="utf-8")
            self.assertEqual(self.calistir("--git", "not.md", cwd=d).returncode, 1)
            self.assertEqual(self.calistir("--git", cwd=d).returncode, 2)


class Surumler(unittest.TestCase):
    def test_surumler_ayni(self):
        import re
        import turkcelint
        kok = BETIK.parents[3]
        oku = lambda *y: kok.joinpath(*y).read_text(encoding="utf-8")
        bulunan = {
            "betik": turkcelint.__version__,
            "plugin": json.loads(oku(".claude-plugin", "plugin.json"))["version"],
            "marketplace": json.loads(oku(".claude-plugin", "marketplace.json"))["plugins"][0]["version"],
            "gemini": json.loads(oku("gemini-extension.json"))["version"],
            "pyproject": re.search(r'^version = "(.+)"', oku("pyproject.toml"), re.M)[1],
            "citation": re.search(r"^version: (.+)$", oku("CITATION.cff"), re.M)[1].strip(),
            "skill": re.search(r'version: "(.+)"', oku("skills", "turkcelint", "SKILL.md"))[1],
        }
        self.assertEqual(len(set(bulunan.values())), 1, bulunan)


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
