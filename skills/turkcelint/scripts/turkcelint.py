#!/usr/bin/env python3
"""Anlam kilidi: Türkçe bir metnin yeniden yazımında anlam taşıyan öğelerin değişip değişmediğini denetler.

Kullanım: python kilit.py KAYNAK CIKTI [--json]
Çıkış: 0 fark yok, 1 fark var, 2 kullanım hatası. Yalnız standart kütüphane.
"""
import argparse
import json
import re
import sys
from collections import Counter

HARF = "a-zçğıöşüâîû"
URL = re.compile(r"https?://[^\s)>\]]+|www\.[^\s)>\]]+")
KOD = re.compile(r"```.*?```|`[^`\n]+`", re.S)
SAYI_SOZ = {"iki": "2", "üç": "3", "dört": "4", "beş": "5", "altı": "6", "yedi": "7",
            "sekiz": "8", "dokuz": "9", "on": "10"}
BIRIMLER = ("saniye", "dakika", "saat", "gün", "hafta", "yıl", "lira", "dolar", "euro", "kişi",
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
    "alt sınır": r"\ben az\b",
    "üst sınır": r"\ben (fazla|çok)\b",
    "önce": r"\bönce(sinde)?\b",
    "sonra": r"\bsonra(sında)?\b",
    "brüt": r"\bbrüt\b",
    "net": r"\bnet\b",
}

OLUMSUZ = re.compile(
    rf"\b(değil\w*|yok\w*|hiçbir\w*|asla)\b"
    rf"|\b[{HARF}]+(?:"
    rf"m[ae]z(?:lar|ler|sınız|siniz)?"
    rf"|m[ıiuü]yor[{HARF}]*"
    rf"|m[ae]d[ıi](?:m|n|k|nız|niz|lar|ler)?"
    rf"|m[ae]m[ıi]ş[{HARF}]*"
    rf"|m[ae]y[ae]c[ae][kğ][{HARF}]*"
    rf"|m[ae]m[ae]l[ıi][{HARF}]*"
    rf"|m[ae]y[ıi]n(?:ız|iz)?"
    rf")\b"
    rf"|\b[{HARF}]{{2,}}(?:s[ıiuü]z)(?:d[ıi]r)?\b"
)
OLUMSUZ_DEGIL = {"namaz", "yılmaz", "elmas", "yalnız", "yalnızca", "sessiz", "temel", "zaman",
                 "tamam", "yaman", "hemen", "kamera", "gemi"}


def kucult(metin):
    return metin.replace("İ", "i").replace("I", "ı").lower()


def sayilar(metin):
    m = kucult(metin)
    m = re.sub(r"\byüzde\s+(\d)", r"%\1", m)
    m = re.sub(rf"\b({'|'.join(SAYI_SOZ)})\b(?=\s+[{HARF}])", lambda x: SAYI_SOZ[x[1]], m)
    bulunan = Counter()
    for x in re.finditer(rf"(%\s?)?(\d+(?:[.,]\d+)*)(\s?%)?(?:\s*([{HARF}]+))?", m):
        deger = ("%" if x[1] or x[3] else "") + x[2]
        sozcuk = x[4] or ""
        birim = next((b for b in BIRIMLER if sozcuk == b or (len(b) > 2 and sozcuk.startswith(b))), "")
        ay = next((a for a in AYLAR if sozcuk.startswith(a)), "")
        bulunan[(deger + " " + (birim or ay)).strip()] += 1
    return bulunan


def ozel_adlar(metin):
    """Cümle başı dışındaki büyük harfli sözcükler ve kısaltmalar (ek kesme imiyle ayrılır)."""
    adlar = set()
    for cumle in re.split(r"(?<=[.!?:])\s+|\n+", metin):
        for i, s in enumerate(re.findall(r"[^\W\d_]+(?:['’][^\W\d_]+)?", cumle)):
            kok = re.split(r"['’]", s)[0]
            kisaltma = len(kok) > 1 and kok.isupper()
            if kisaltma or (kok[0].isupper() and (i > 0 or "'" in s or "’" in s)):
                adlar.add(kucult(kok))
    return adlar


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
    duz_k, duz_c = (URL.sub(" ", KOD.sub(" ", t)) for t in (kaynak, cikti))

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


def main(argv=None):
    p = argparse.ArgumentParser(description="Türkçe yeniden yazımda anlam kilidi")
    p.add_argument("kaynak")
    p.add_argument("cikti")
    p.add_argument("--json", action="store_true", help="makine okunur çıktı")
    a = p.parse_args(argv)
    for akis in (sys.stdout, sys.stderr):
        akis.reconfigure(encoding="utf-8")
    try:
        metinler = []
        for yol in (a.kaynak, a.cikti):
            with open(yol, encoding="utf-8-sig") as f:
                metinler.append(f.read())
    except (OSError, UnicodeDecodeError) as hata:
        print(f"okunamadı: {hata}", file=sys.stderr)
        return 2
    sonuc = denetle(*metinler)
    if a.json:
        print(json.dumps(sonuc, ensure_ascii=False))
    else:
        print("Anlam kilidi: " + ("fark yok" if sonuc["geçti"] else f"{len(sonuc['farklar'])} fark"))
        for f in sonuc["farklar"]:
            print(f"- {f['tür']}: kaynakta {f['kaynakta']} | çıktıda {f['çıktıda']}")
        for u in sonuc["uyarılar"]:
            print(f"! {u}")
    return 0 if sonuc["geçti"] else 1


if __name__ == "__main__":
    sys.exit(main())
