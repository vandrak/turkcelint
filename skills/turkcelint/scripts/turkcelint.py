#!/usr/bin/env python3
"""Anlam kilidi: Türkçe bir metnin yeniden yazımında anlam taşıyan öğelerin değişip değişmediğini denetler.

Kullanım:
  turkcelint KAYNAK CIKTI [--json] [--renk]    iki dosya
  turkcelint KAYNAK_DIZIN CIKTI_DIZIN          aynı adlı dosyalar çift çift (.txt, .md)
  turkcelint --git DOSYA...                    son işlemeye (HEAD) göre değişikliği denetler
Çıkış: 0 fark yok, 1 fark var, 2 kullanım hatası. Yalnız standart kütüphane.
"""
import argparse
import json
import pathlib
import re
import subprocess
import sys
from collections import Counter
from decimal import Decimal, InvalidOperation

__version__ = "0.4.0"

HARF = "a-zçğıöşüâîû"
URL = re.compile(r"https?://[^\s)>\]]+|www\.[^\s)>\]]+")
KOD = re.compile(r"```.*?```|`[^`\n]+`", re.S)
SAYI_SOZ = {"iki": "2", "üç": "3", "dört": "4", "beş": "5", "altı": "6", "yedi": "7",
            "sekiz": "8", "dokuz": "9", "on": "10"}
BIRIMLER = ("saniye", "dakika", "saat", "gün", "hafta", "yıl", "lira", "dolar", "euro", "avro", "eur", "kişi",
            "adet", "karakter", "puan", "yaş", "kat", "kez", "kere", "kb", "mb", "gb", "tb",
            "ms", "sn", "tl", "usd", "kg", "km", "cm", "ay")
AYLAR = ("ocak", "şubat", "mart", "nisan", "mayıs", "haziran", "temmuz", "ağustos",
         "eylül", "ekim", "kasım", "aralık")

# Sınıf adı -> desen. Sınıflar "var / yok" olarak karşılaştırılır.
SINIFLAR = {
    "koşul": rf"\b(eğer|şayet|takdirde|halinde|durumunda|ise)\b|[{HARF}]+(rsa|rse|rsanız|rseniz|rsak|rsek|diyse|dıysa)\b",
    "zorunluluk": rf"[{HARF}]+(malı|meli)(sınız|siniz|yız|yiz|dır|dir)?\b|\b(gerek(ir|iyor|li|lidir)|zorunlu\w*|zorunda\w*|mecbur\w*|şart|lazım)\b|[{HARF}]+m[ae]y[ıi]n(ız|iz)?\b",
    "olasılık": rf"[{HARF}]*(abil|ebil)(ir|ecek|iyor)[{HARF}]*|\b(belki|muhtemel\w*|olası\w*|sanırım)\b",
    "kısmilik": r"\b(bazı\w*|bazen|çoğu\w*|genellikle|genelde|birçok|kimi)\b",
    "genelleme": r"\b(tüm|bütün|hep|hepsi\w*|daima|her zaman|her (gece|gün)|kesinlikle|mutlaka)\b",
    "yaklaşıklık": r"\b(yaklaşık|tahminen|aşağı yukarı|civarında)\b",
    "sınırlama": r"\b(yalnız|yalnızca|sadece)\b",
    "karşıtlık": r"\b(ama|fakat|ancak|rağmen|karşın|aksine|oysa)\b",
    "istisna": r"\b(hariç|haricinde|dışında|dışındaki|müstesna)\b",
    "alt sınır": r"\ben az\b",
    "üst sınır": r"\ben (fazla|çok)\b",
    "önce": r"\bönce(sinde)?\b",
    "sonra": r"\bsonra(sında)?\b",
    "brüt": r"\bbrüt\b",
    "net": r"\bnet\b",
}

OLUMSUZ = re.compile(
    rf"\b(değil\w*|yok\w*|hiçbir\w*|hiç|asla)\b"
    rf"|\b[{HARF}]+(?:"
    rf"m[ae]z(?:lar|ler|sınız|siniz)?"
    rf"|m[ıiuü]yor[{HARF}]*"
    rf"|m[ae]d[ıi](?:m|n|k|nız|niz|lar|ler)?"
    rf"|m[ae]m[ıi]ş[{HARF}]*"
    rf"|m[ae]y[ae]c[ae][kğ][{HARF}]*"
    rf"|m[ae]m[ae]l[ıi][{HARF}]*"
    rf"|m[ae]y[ıi]n(?:ız|iz)?"
    rf"|m[ae](?:den|dan)"
    rf"|m[ae]ks[ıi]z[ıi]n"
    rf")\b"
    rf"|\b[{HARF}]{{2,}}(?:s[ıiuü]z)(?:d[ıi]r)?\b"
)
OLUMSUZ_DEGIL = {"namaz", "yılmaz", "elmas", "yalnız", "yalnızca", "sessiz", "temel", "zaman",
                 "tamam", "yaman", "hemen", "kamera", "gemi"}


def kucult(metin):
    return metin.replace("İ", "i").replace("I", "ı").lower()


PARA_ESKI = {"lira": "tl", "dolar": "usd", "avro": "eur", "euro": "eur"}
CARPAN = {"bin": 10**3, "milyon": 10**6, "milyar": 10**9}
SEMBOL = {"₺": "TL", "$": "USD", "€": "EUR"}


def sembol_ac(metin):
    """₺500 -> 500 TL: simge ile yazılan para birimi, sözcükle yazılanla aynı sayılır."""
    return re.sub(rf"([{''.join(SEMBOL)}])\s?(\d+(?:[.,]\d+)*)", lambda x: f"{x[2]} {SEMBOL[x[1]]}", metin)


def duz_sayi(s):
    """1.200 -> 1200, 1.200,50 -> 1200.5, 1,5 -> 1.5. Belirsiz 3.5 olduğu gibi kalır."""
    if re.fullmatch(r"\d{1,3}(?:\.\d{3})+(?:,\d+)?", s):
        s = s.replace(".", "")
    return s.replace(",", ".")


def carpan_ac(m):
    """'5 bin', '1,5 milyon' -> tam sayı; yazım biçimi (5 bin / 5.000) fark sayılmaz."""
    try:
        d = Decimal(duz_sayi(m[1])) * CARPAN[m[2]]
    except InvalidOperation:
        return m[0]
    return str(int(d)) if d == d.to_integral_value() else m[0]


def sayilar(metin):
    m = kucult(metin)
    m = re.sub(r"\byüzde\s+(\d)", r"%\1", m)
    m = sembol_ac(m)
    m = re.sub(rf"(\d+(?:[.,]\d+)*)\s+({'|'.join(CARPAN)})\b", carpan_ac, m)
    m = re.sub(rf"\b({'|'.join(SAYI_SOZ)})\b(?=\s+[{HARF}])", lambda x: SAYI_SOZ[x[1]], m)
    bulunan = Counter()
    for x in re.finditer(rf"(%\s?)?(\d+(?:[.,]\d+)*)(\s?%)?(?:\s*([{HARF}]+))?", m):
        deger = ("%" if x[1] or x[3] else "") + duz_sayi(x[2])
        sozcuk = x[4] or ""
        birim = next((b for b in BIRIMLER if sozcuk == b or (len(b) > 2 and sozcuk.startswith(b))), "")
        birim = PARA_ESKI.get(birim, birim)
        ay = next((a for a in AYLAR if sozcuk.startswith(a)), "")
        bulunan[(deger + " " + (birim or ay)).strip()] += 1
    return bulunan


ALINTI = re.compile(r"“([^”\n]{3,})”|\"([^\"\n]{3,})\"|«([^»\n]{3,})»")


def alintilar(metin):
    return Counter(" ".join(next(g for g in x if g).split()) for x in ALINTI.findall(metin))


def ozel_adlar(metin):
    """Cümle başı dışındaki büyük harfli sözcükler ve kısaltmalar (ek kesme imiyle ayrılır)."""
    adlar = set()
    for cumle in re.split(r"(?<=[.!?:])\s+|\n+", metin):
        for i, s in enumerate(re.findall(r"[^\W\d_]+(?:['’][^\W\d_]+)?", cumle)):
            kok = re.split(r"['’]", s)[0]
            kisaltma = len(kok) > 1 and kok.isupper()
            if kisaltma or (kok[0].isupper() and (i > 0 or "'" in s or "’" in s)):
                adlar.add(kucult(kok))
    return adlar - {"tl", "usd", "eur"}  # para birimi sayı denetiminde zaten var; lira ile TL aynıdır


def gecer_mi(ad, sozcukler):
    govde = ad[:-1] if len(ad) > 4 else ad  # ünsüz yumuşaması: kitap -> kitab-
    return any(s.startswith(govde) for s in sozcukler)


def olumsuzluk(metin):
    m = kucult(metin)
    return [x[0] for x in OLUMSUZ.finditer(m) if x[0] not in OLUMSUZ_DEGIL]


def denetle(kaynak, cikti):
    farklar = []

    def fark(tur, once, sonra):
        farklar.append({"tür": tur, "kaynakta": once, "çıktıda": sonra})

    for tur, desen in (("kod", KOD), ("url", URL)):
        a = Counter(x.rstrip(".,;") for x in desen.findall(kaynak))
        b = Counter(x.rstrip(".,;") for x in desen.findall(cikti))
        if a != b:
            fark(tur, sorted((a - b).elements()), sorted((b - a).elements()))
    duz_k, duz_c = (sembol_ac(URL.sub(" ", KOD.sub(" ", t))) for t in (kaynak, cikti))

    a, b = alintilar(duz_k), alintilar(duz_c)
    if a != b:
        fark("alıntı", sorted((a - b).elements()), sorted((b - a).elements()))

    a, b = sayilar(duz_k), sayilar(duz_c)
    if a != b:
        fark("sayı/birim", sorted((a - b).elements()), sorted((b - a).elements()))

    soz_k = set(re.findall(r"[^\W\d_]+", kucult(duz_k)))
    soz_c = set(re.findall(r"[^\W\d_]+", kucult(duz_c)))
    kayip = sorted(x for x in ozel_adlar(duz_k) if not gecer_mi(x, soz_c))
    yeni = sorted(x for x in ozel_adlar(duz_c) if not gecer_mi(x, soz_k))
    if kayip or yeni:
        fark("özel ad", kayip, yeni)

    a, b = olumsuzluk(duz_k), olumsuzluk(duz_c)
    if len(a) % 2 != len(b) % 2 or bool(a) != bool(b):
        fark("olumsuzluk", a, b)

    for sinif, desen in SINIFLAR.items():
        a = [x[0] for x in re.finditer(desen, kucult(duz_k))]
        b = [x[0] for x in re.finditer(desen, kucult(duz_c))]
        if bool(a) != bool(b):
            fark(sinif, a, b)

    uyarilar = []
    oran = len(cikti.strip()) / max(len(kaynak.strip()), 1)
    if oran < 0.7 or oran > 1.5:
        uyarilar.append(f"uzunluk %{round((oran - 1) * 100):+d} değişti")
    n1, n2 = (len(re.findall(r"[.!?](?:\s|$)", t)) for t in (kaynak, cikti))
    if n1 != n2:
        uyarilar.append(f"cümle sayısı {n1} -> {n2}")
    return {"geçti": not farklar, "farklar": farklar, "uyarılar": uyarilar}


UZANTILAR = {".txt", ".md", ".markdown"}
RENK = {"fark": "\033[31m", "iyi": "\033[32m", "uyari": "\033[33m", "son": "\033[0m"}


def oku(yol):
    with open(yol, encoding="utf-8-sig") as f:
        return f.read()


def git_eski(yol):
    """Dosyanın HEAD'deki sürümü; yeni (izlenmeyen) dosyada None."""
    yol = pathlib.Path(yol).resolve()
    r = subprocess.run(["git", "show", f"HEAD:./{yol.name}"], cwd=yol.parent, capture_output=True)
    return r.stdout.decode("utf-8-sig") if r.returncode == 0 else None


def metin_rapor(ad, sonuc, renk):
    boya = (lambda t, k: RENK[k] + t + RENK["son"]) if renk else (lambda t, k: t)
    baslik = "Anlam kilidi" + (f" [{ad}]" if ad else "") + ": "
    if sonuc["geçti"]:
        satirlar = [baslik + boya("fark yok", "iyi")]
    else:
        satirlar = [baslik + boya(f"{len(sonuc['farklar'])} fark", "fark")]
    for f in sonuc["farklar"]:
        satirlar.append(boya(f"- {f['tür']}: kaynakta {f['kaynakta']} | çıktıda {f['çıktıda']}", "fark"))
    for u in sonuc["uyarılar"]:
        satirlar.append(boya(f"! {u}", "uyari"))
    return "\n".join(satirlar)


def dizin_ciftleri(kd, cd):
    kd, cd = pathlib.Path(kd), pathlib.Path(cd)
    for k in sorted(x for x in kd.rglob("*") if x.suffix.lower() in UZANTILAR):
        yield str(k.relative_to(kd)), k, cd / k.relative_to(kd)


def main(argv=None):
    p = argparse.ArgumentParser(description="Türkçe yeniden yazımda anlam kilidi")
    p.add_argument("yollar", nargs="*", help="KAYNAK CIKTI (dosya ya da dizin) ya da --git ile DOSYA...")
    p.add_argument("--json", action="store_true", help="makine okunur çıktı")
    p.add_argument("--renk", action="store_true", help="terminalde renkli çıktı")
    p.add_argument("--git", action="store_true", help="her dosyayı HEAD'deki sürümüyle karşılaştır")
    p.add_argument("--version", action="version", version=f"turkcelint {__version__}")
    a = p.parse_args(argv)
    for akis in (sys.stdout, sys.stderr):
        akis.reconfigure(encoding="utf-8")

    cift = []  # (ad, kaynak metni ya da None, çıktı metni ya da None, hata)
    try:
        if a.git:
            if not a.yollar:
                raise ValueError("--git için en az bir dosya verin")
            for yol in a.yollar:
                eski = git_eski(yol)
                if eski is None:
                    continue  # yeni dosya: karşılaştıracak sürüm yok
                cift.append((yol, eski, oku(yol)))
        elif len(a.yollar) == 2:
            k, c = a.yollar
            if pathlib.Path(k).is_dir() and pathlib.Path(c).is_dir():
                for ad, ky, cy in dizin_ciftleri(k, c):
                    cift.append((ad, oku(ky), oku(cy) if cy.is_file() else None))
            else:
                cift.append(("", oku(k), oku(c)))
        else:
            raise ValueError("KAYNAK ve CIKTI verin (ya da --git DOSYA...)")
    except (OSError, UnicodeDecodeError, ValueError, FileNotFoundError) as hata:
        print(f"okunamadı: {hata}", file=sys.stderr)
        return 2

    sonuclar = []
    for ad, kaynak, cikti in cift:
        if cikti is None:
            sonuc = {"geçti": False, "uyarılar": [],
                     "farklar": [{"tür": "eksik dosya", "kaynakta": [ad], "çıktıda": []}]}
        else:
            sonuc = denetle(kaynak, cikti)
        sonuclar.append((ad, sonuc))
    gecti = all(s["geçti"] for _, s in sonuclar)

    if a.json:
        if len(sonuclar) == 1 and not sonuclar[0][0]:
            print(json.dumps(sonuclar[0][1], ensure_ascii=False))
        else:
            print(json.dumps({"geçti": gecti, "dosyalar": {ad: s for ad, s in sonuclar}}, ensure_ascii=False))
    else:
        for ad, sonuc in sonuclar:
            print(metin_rapor(ad, sonuc, a.renk))
        if len(sonuclar) > 1:
            print(f"{len(sonuclar)} dosya, {sum(not s['geçti'] for _, s in sonuclar)} dosyada fark")
    return 0 if gecti else 1


if __name__ == "__main__":
    sys.exit(main())
