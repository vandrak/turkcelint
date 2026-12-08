<img src="docs/img/logo.svg" width="96" alt="turkcelint logo">

# turkcelint

**Türkçe metinleri düzeltirken neyin değiştiğini kural tabanlı olarak denetleyen ajan skill'i ve Python CLI.**
*A zero-dependency Python CLI and AI agent skill that audits Turkish text edits for semantic drift.*

[![Sürüm](https://img.shields.io/github/v/release/vandrak/turkcelint?label=s%C3%BCr%C3%BCm)](https://github.com/vandrak/turkcelint/releases) [![Lisans: MIT](https://img.shields.io/badge/lisans-MIT-blue)](LICENSE) ![Python 3.8+](https://img.shields.io/badge/python-3.8%2B-3776AB) ![Bağımlılık yok](https://img.shields.io/badge/ba%C4%9F%C4%B1ml%C4%B1l%C4%B1k-0-brightgreen) [![Agent Skill](https://img.shields.io/badge/Agent%20Skill-SKILL.md-8A2BE2)](https://agentskills.io/specification)

[English](README.en.md)

`turkcelint`, yapay zekâ ile yeniden yazılan Türkçe metinlerdeki sayı, birim, tarih, URL, kod, özel ad, olumsuzluk, koşul, zorunluluk ve mantık bağlacı değişikliklerini karşılaştırır. Bir "AI dedektörü atlatma" (humanizer) aracı değildir. Yalnız Python standart kütüphanesini kullanır, ağ veya model çağrısı yapmaz. JSON ve çıkış kodu (`0` fark yok, `1` fark var) üretir; skill bu sonuçla ajana en fazla 2 onarım denemesi yaptırır.

![Örnek: 15 gün 5 güne dönünce anlam kilidi 5 fark bildirir](docs/img/overview.svg)

## 10 saniyede dene

```bash
git clone https://github.com/vandrak/turkcelint && cd turkcelint
python skills/turkcelint/scripts/turkcelint.py examples/kaynak.txt examples/cikti.txt
```

```text
Anlam kilidi: 3 fark
- olumsuzluk: kaynakta ['alınmaz', 'alınmaz'] | çıktıda ['ücretsizdir']
- zorunluluk: kaynakta [] | çıktıda ['yapmalısınız']
- olasılık: kaynakta ['yapılabilir'] | çıktıda []
```

Kaynakta başvuru "yapılabilir"di, çıktıda "yapmalısınız" oldu; "değerlendirmeye alınmaz" da "incelenir"e döndü. Okuyunca akıcı görünen bu çıktı iki kuralı tersine çevirmiş. Doğru yeniden yazım `examples/cikti-dogru.txt`'te: aynı komut ona "fark yok" der.

## Yapay zekâ ajanınla kur

Aşağıdaki metni ajanınıza (Claude Code, Codex, Gemini CLI, Cursor…) olduğu gibi yapıştırın:

```text
https://github.com/vandrak/turkcelint deposundaki turkcelint skill'ini bu makineye kur.
1. Claude Code'daysan şu iki komutu çalıştır:
   claude plugin marketplace add vandrak/turkcelint
   claude plugin install turkcelint@turkcelint
   Başka bir ortamdaysan depoyu geçici bir klasöre klonla ve içinde `python kur.py` çalıştır;
   ne yapacağını bana göster, onaylarsam `python kur.py --yaz` ile kur
   (Antigravity, Hermes, Copilot, Cline, Kiro için `--hedef <ad>` ekle).
2. Doğrula: depoyu henüz klonlamadıysan geçici bir klasöre klonla; o klasörde
   python skills/turkcelint/scripts/turkcelint.py examples/kaynak.txt examples/cikti.txt
   komutu "3 fark" yazmalı ve 1 koduyla çıkmalı. `python` yoksa `python3` ya da `py -3` dene.
3. Neyi nereye kurduğunu bana bildir; oturumu yeniden başlatmam gerekiyorsa söyle.
```

Kurulumdan sonra "bu metni anlamını bozmadan sadeleştir" demeniz yeterli. Ajanlar için özet: [llms.txt](llms.txt).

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

## Katkı

"Denenmedi" yazan bir ortamda denediyseniz ya da kilit yanlış sonuç verdiyse [issue formlarından](https://github.com/vandrak/turkcelint/issues/new/choose) birini doldurun. Kod katkısı için [CONTRIBUTING.md](CONTRIBUTING.md) ve [AGENTS.md](AGENTS.md). Akademik çalışmada kullanırsanız atıf bilgisi [CITATION.cff](CITATION.cff)'te.

## İlgili projeler

- [turkce-tetik](https://github.com/vandrak/turkce-tetik): Türkçe istekleri uygun skill'e yönlendiren istem kancası. turkcelint, Türkçe tetiklerini `SKILL.md` içindeki `metadata: turkce-tetik` alanında taşır ("metni sadeleştir", "çeviri kokuyor", "anlamı bozmadan yeniden yaz"…). İkisini aynı ajana kurmanız yeterli: turkce-tetik bu isteklerde turkcelint'i önerir, ek ayar gerekmez. turkce-tetik olmadan da turkcelint aynı çalışır; ajan skill'i açıklamasından seçer. Bu alanı öbür ajanlar yok sayar.
- [2gb-vram-llm-orchestrator](https://github.com/vandrak/2gb-vram-llm-orchestrator): 2 GB VRAM'li bir GPU'da yerel modelleri çalıştırma kurulumu. turkcelint model çağırmadığı için yerel modelle yeniden yazılan metni de aynı makinede denetler.

## Geliştiren

[Süleyman Arif Gürü](https://www.sektorpostasi.com/yazarlar/suleyman-arif-guru/), dijital pazarlama ve SEO uzmanı. Türkçe SEO, yapay zekâ araması ve ölçümleme üzerine yazılarını [Sektör Postası](https://www.sektorpostasi.com/)'nda yayımlıyor; diğer araçları için [github.com/vandrak](https://github.com/vandrak).

## Lisans

[MIT Lisansı](LICENSE) © 2026 vandrak. Kodu ticari projeler dahil özgürce kullanabilir, değiştirebilir ve dağıtabilirsiniz; telif ve lisans bildirimini korumanız yeterli. Yazılım "olduğu gibi", garantisiz sunulur.
