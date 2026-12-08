<img src="docs/img/logo.svg" width="96" alt="turkcelint logo">

# turkcelint

**Türkçe metinleri düzeltirken neyin değiştiğini kural tabanlı olarak denetleyen ajan skill'i ve Python CLI.**
*A zero-dependency Python CLI and AI agent skill that audits Turkish text edits for semantic drift.*

[English](README.en.md)

`turkcelint`, yapay zekâ ile yeniden yazılan Türkçe metinlerdeki sayı, birim, tarih, URL, kod, özel ad, olumsuzluk, koşul, zorunluluk ve mantık bağlacı değişikliklerini karşılaştırır. Bir "AI dedektörü atlatma" (humanizer) aracı değildir. Yalnız Python standart kütüphanesini kullanır, ağ veya model çağrısı yapmaz. JSON ve çıkış kodu (`0` fark yok, `1` fark var) üretir; skill bu sonuçla ajana en fazla 2 onarım denemesi yaptırır.

![Örnek: 15 gün 5 güne dönünce anlam kilidi 5 fark bildirir](docs/img/overview.svg)

## Kurulum

### Claude Code eklentisi (önerilen)

```text
/plugin install turkcelint --marketplace vandrak/turkcelint
```

Pazar yerini eklemek için `y`, sonra kapsamı seçin. Betik için Python 3 gerekir, başka bağımlılık yok.

### Elle kurulum

`skills/turkcelint` klasörünü aracınızın skill klasörüne kopyalayın:

```bash
git clone https://github.com/vandrak/turkcelint
cp -r turkcelint/skills/turkcelint ~/.claude/skills/    # Claude Code
cp -r turkcelint/skills/turkcelint ~/.agents/skills/    # ~/.agents/skills okuyan araçlar (ör. Codex)
```

Sonra "bu metni anlamını bozmadan sadeleştir" demeniz yeterli.

## Komut satırı

```bash
python skills/turkcelint/scripts/kilit.py kaynak.txt cikti.txt
```

macOS ve Linux'ta `python` yoksa `python3` kullanın.

```text
Anlam kilidi: 2 fark
- sayı/birim: kaynakta ['14 gün'] | çıktıda ['30 gün']
- olasılık: kaynakta ['yapılabilir'] | çıktıda []
```

`--json` makine okunur çıktı verir. Çıkış kodu: `0` fark yok, `1` fark var, `2` kullanım veya okuma hatası.

## Neye bakar

| Engelleyen farklar | Yalnız uyarı |
|---|---|
| sayı ve birim, tarih, bağlantı, kod, özel ad, olumsuzluk, koşul, zorunluluk, olasılık, kısmilik, genelleme, yaklaşıklık, sınırlama, karşıtlık, alt/üst sınır, önce/sonra, brüt/net | uzunluk oranı, cümle sayısı |

## Ölçüm

110 elle yazılmış cümle çifti, 31'i ek ve ses değişimi içeren doğru yeniden yazım.

| Küme | Yanlış alarm | Kaçan anlam değişikliği |
|---|---|---|
| Ayar (kurallar buna bakarak düzeltildi) | 1/30 | 0/26 |
| Ayrılmış (hatalarına bakılmadı) | 3/30 | 1/24 |

Çalıştırmak için: `python tests/olc.py`.

Bu sayılar sınırlıdır. Vakaları ve kuralları aynı geliştirme süreci yazdı, bağımsız hakem yok. Cümleler kısa ve tek tek. Gerçek, uzun metinlerdeki oranlar ölçülmedi.

## Sınırlar

- Özne-nesne yer değişimini yakalamaz: "Ali Veli'yi aradı" ile "Veli Ali'yi aradı" aynı görünür.
- Etken-edilgen kaymasını ve eş anlamlı olmayan sözcük değişimini yakalamaz ("arttı" → "azaldı").
- Sınıfları "var / yok" diye karşılaştırır. Metinde iki koşuldan biri düşerse görmeyebilir.
- Cümle başındaki özel adı, kesme imi yoksa tanımaz.
- **"Fark yok", "anlam aynı" demek değildir.** Önemli metni insan okumalıdır.

## Sık Sorulan Sorular

**turkcelint bir AI dedektörü atlatma (humanizer) aracı mı?**
Hayır. Metni "insan gibi göstermek" için yazılmadı. Yeniden yazımda sayı, birim, olumsuzluk, koşul ve kesinlik ifadelerinin korunup korunmadığını denetler.

**Hangi anlam kaymalarını yakalamaz?**
Özne-nesne yer değişimini, etken-edilgen kaymasını ve karşıt sözcük değişimini ("arttı" → "azaldı") yakalamaz. `0` çıkış kodu "anlam aynı" değil, "denetlenen öğelerde fark bulunmadı" demektir.

**Doğruluk ölçümü nedir?**
Elle yazılmış 110 cümle çiftinin ayrılmış kümesinde yanlış alarm 3/30, kaçan anlam değişikliği 1/24. Vakalar ve kurallar aynı geliştirme sürecinde yazıldı. Uzun ve bağımsız metinlerde ölçüm yapılmadı.

**Hangi bağımlılıkları gerektirir?**
Yalnız Python standart kütüphanesi. Harici paket, API anahtarı veya internet gerekmez.

## Teşekkür

Fikir, Japonca yazım skill'i [yomiyasu](https://github.com/nanaism/yomiyasu) projesinden esinlendi. Bu proje bağımsızdır, yomiyasu'nun resmi bir sürümü değildir; oradan kod veya metin alınmadı.

## Lisans

MIT
