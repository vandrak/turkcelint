<img src="docs/img/logo.svg" width="96" alt="turkcelint logo">

# turkcelint

**Türkçe metinleri düzeltirken neyin değiştiğini kural tabanlı olarak denetleyen ajan skill'i ve Python CLI.**
*A zero-dependency Python CLI and AI agent skill that audits Turkish text edits for semantic drift.*

[English](README.en.md)

`turkcelint`, yapay zekâ ile yeniden yazılan Türkçe metinlerdeki sayı, birim, tarih, URL, kod, özel ad, olumsuzluk, koşul, zorunluluk ve mantık bağlacı değişikliklerini karşılaştırır. Bir "AI dedektörü atlatma" (humanizer) aracı değildir. Yalnız Python standart kütüphanesini kullanır, ağ veya model çağrısı yapmaz. JSON ve çıkış kodu (`0` fark yok, `1` fark var) üretir; skill bu sonuçla ajana en fazla 2 onarım denemesi yaptırır.

![Örnek: 15 gün 5 güne dönünce anlam kilidi 5 fark bildirir](docs/img/overview.svg)

## Kurulum

turkcelint bir [Agent Skills](https://agentskills.io/specification) skill'i (`skills/turkcelint/SKILL.md`) ile ona eşlik eden tek dosyalık bir Python betiğinden oluşur. SKILL.md okuyan her ajan ortamında çalışır; betik için Python 3 yeterli.

### Hızlı kurulum (çoğu ortam)

```bash
git clone https://github.com/vandrak/turkcelint
cd turkcelint
python kur.py            # ne yapacağını gösterir
python kur.py --yaz      # ~/.agents/skills/turkcelint altına kopyalar
python kur.py --hepsi --yaz   # makinede bulunan bütün ortamların skill klasörlerine
```

`~/.agents/skills` ortak yoldur. Eski bir kopya varsa `~/.turkcelint-yedek/` altına taşınır.

### Ortamlara göre

| Ortam | Kurulum | Durum |
|---|---|---|
| Claude Code | `/plugin marketplace add vandrak/turkcelint` sonra `/plugin install turkcelint@turkcelint` | denendi |
| Codex CLI | `python kur.py --yaz` (`~/.agents/skills`) | belgelere göre, denenmedi |
| Gemini CLI | `gemini extensions install https://github.com/vandrak/turkcelint` ya da `python kur.py --yaz` | belgelere göre, denenmedi |
| Antigravity (agy) | `python kur.py --hedef antigravity --yaz` | belgelere göre, denenmedi |
| OpenCode | `python kur.py --yaz` | belgelere göre, denenmedi |
| Hermes Agent | `python kur.py --hedef hermes --yaz` | belgelere göre, denenmedi |
| Cursor, Amp, Goose, Qwen Code, Factory Droid, Windsurf/Devin, Roo, Kilo | `python kur.py --yaz` | belgelere göre, denenmedi |
| GitHub Copilot | `python kur.py --hedef copilot --yaz` | belgelere göre, denenmedi |
| Cline | `python kur.py --hedef cline --yaz` | belgelere göre, denenmedi |
| Kiro | `python kur.py --hedef kiro --yaz` (Kiro CLI 3.7.1+ `~/.agents/skills` da okur) | belgelere göre, denenmedi |
| Aider ve skill okumayan araçlar | Komut satırı aracı + talimat dosyasına bir satır | elle |

"Belgelere göre" satırları ortamların Aralık 2026 belgelerine dayanır; bu sürümde o ortamlarda çalıştırılmadı. Sorun görürseniz issue açın.

Kurduktan sonra "bu metni anlamını bozmadan sadeleştir" demeniz yeterli.

## Komut satırı

Skill olmadan da kullanılır:

```bash
python skills/turkcelint/scripts/turkcelint.py kaynak.txt cikti.txt
# ya da kurulu komut olarak
pipx install git+https://github.com/vandrak/turkcelint
uvx --from git+https://github.com/vandrak/turkcelint turkcelint kaynak.txt cikti.txt
```

macOS ve Linux'ta `python` yoksa `python3` kullanın. Skill okumayan bir ajana talimat dosyasında (`AGENTS.md`, `CONVENTIONS.md` vb.) "Türkçe metni yeniden yazdıktan sonra `turkcelint kaynak.txt cikti.txt --json` çalıştır, fark varsa onar" demek yeterli.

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

0.3 sürümündeki noktalama ve "onarırken yeni kalıp üretme" kuralları şu MIT lisanslı Türkçe yazım skill'lerindeki fikirlerden esinlendi (metin alınmadı): [turkce-humanizer](https://github.com/bushrabeg/turkce-humanizer), [turkish-anti-ai-skill](https://github.com/yucezerey/turkish-anti-ai-skill), [turkish-native](https://github.com/oguzhankayan/turkish-native), [turkish-humanify](https://github.com/durmazoguzhan/turkish-humanify). Bu skill'ler metni doğallaştırmaya odaklanır; turkcelint ise doğallaştırmanın anlamı bozup bozmadığını denetler. Birlikte kullanılabilirler.

## Lisans

[MIT Lisansı](LICENSE) © 2026 vandrak. Kodu ticari projeler dahil özgürce kullanabilir, değiştirebilir ve dağıtabilirsiniz; telif ve lisans bildirimini korumanız yeterli. Yazılım "olduğu gibi", garantisiz sunulur.
