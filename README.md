<img src="docs/img/logo.svg" width="96" alt="turkcelint logo">

# turkcelint

**Türkçe metni yeniden yazan bir yapay zekânın anlamı bozup bozmadığını denetleyen ajan skill'i; std-only Rust binary & zero-dependency Python CLI.**
*A std-only Rust binary & zero-dependency Python CLI and AI agent skill that audits Turkish text edits for semantic drift.*

[![Sürüm](https://img.shields.io/github/v/release/vandrak/turkcelint?label=s%C3%BCr%C3%BCm)](https://github.com/vandrak/turkcelint/releases) [![Rust CI](https://github.com/vandrak/turkcelint/actions/workflows/rust.yml/badge.svg)](https://github.com/vandrak/turkcelint/actions/workflows/rust.yml) [![Lisans: MIT](https://img.shields.io/badge/lisans-MIT-blue)](LICENSE) ![Rust std-only](https://img.shields.io/badge/rust-std--only-DEA584) ![Python 3.8+](https://img.shields.io/badge/python-3.8%2B-3776AB) ![Bağımlılık yok](https://img.shields.io/badge/ba%C4%9F%C4%B1ml%C4%B1l%C4%B1k-0-brightgreen) [![Agent Skill](https://img.shields.io/badge/Agent%20Skill-SKILL.md-8A2BE2)](https://agentskills.io/specification)

[English](README.en.md)

Yapay zekâ bir metni "düzeltirken" "olabilir"i "olur"a çevirebilir, bir olumsuzluğu atabilir, rakamı değiştirebilir. `turkcelint` kaynak ile yeniden yazımı karşılaştırır ve bu farkları listeler. Model ya da ağ çağrısı yapmaz, metni kaydetmez.

**Rust-first:** `turkcelint-rs` (`v0.5.0`) std-only, 0 bağımlılık, `135/135` Python paritesi; soğuk açılış `87.6 -> 8.2 ms` (10.7x). Python CLI eşdeğer alternatif olarak kalır. AI dedektörü atlatma aracı değildir.

![Örnek: yeniden yazımda 5 anlam değişikliği bulundu](docs/img/overview.svg)

## 10 saniyede dene

```bash
git clone https://github.com/vandrak/turkcelint && cd turkcelint
cargo run --quiet --manifest-path rust/Cargo.toml -- examples/kaynak.txt examples/cikti.txt
```

```text
Anlam kilidi: 3 fark
- olumsuzluk: kaynakta ['alınmaz', 'alınmaz'] | çıktıda ['ücretsizdir']
- zorunluluk: kaynakta [] | çıktıda ['yapmalısınız']
- olasılık: kaynakta ['yapılabilir'] | çıktıda []
```

Kaynakta başvuru "yapılabilir"di, çıktıda "yapmalısınız" oldu. "Değerlendirmeye alınmaz" da "incelenir"e döndü. Çıktı akıcı okunuyor ama iki kuralı tersine çevirmiş. Doğru yeniden yazım `examples/cikti-dogru.txt`'te, aynı komut ona "fark yok" der.

<details>
<summary>Python alternatifi</summary>

```bash
python skills/turkcelint/scripts/turkcelint.py examples/kaynak.txt examples/cikti.txt
```
</details>

## Ne denetler

| Denetim | Örnek |
|---|---|
| Sayı ve birim | `3 gün` → `3 hafta`; `%5` ile `yüzde 5` aynıdır |
| Para birimi | `₺500`, `500 TL`, `500 lira` aynıdır; `$500` farklıdır. `5 bin` ile `5.000` aynıdır |
| Tarih, bağlantı, kod | `15 Ocak`, URL ve `` `kod` `` aynen kalmalı |
| Alıntı | Tırnak içindeki metin değişirse bildirilir |
| Özel ad ve kısaltma | Cümle başı dışındaki büyük harfli sözcükler |
| Olumsuzluk | `-ma/-me`, `-sız`, `-madan/-meden`, `değil`, `yok`, `hiç`, `asla` |
| Koşul, zorunluluk, olasılık | `eğer`, `-malı`, `-ebilir` ve benzerleri |
| Kısmilik, genelleme, sınır | `bazı`/`tüm`, `yaklaşık`, `yalnızca`, `en az`/`en çok`, `önce`/`sonra`, `brüt`/`net`, `hariç` |

Uzunluk oranı ve cümle sayısı yalnız uyarıdır, çıkış kodunu etkilemez.

## Kullanım

```bash
turkcelint kaynak.txt cikti.txt              # iki dosya
turkcelint kaynak_dizin cikti_dizin          # aynı adlı .txt ve .md dosyaları çift çift
turkcelint --git notlar.md                   # dosyayı son işlemedeki (HEAD) hâliyle karşılaştır
turkcelint kaynak.txt cikti.txt --json       # makine okunur çıktı
turkcelint kaynak.txt cikti.txt --renk       # terminalde renkli
```

Çıkış kodu: `0` fark yok, `1` fark var, `2` kullanım ya da okuma hatası. Dizin modunda çıktı dizininde karşılığı olmayan dosya fark sayılır.

### pre-commit kancası

Değişen Markdown ve metin dosyalarını işlemeden önce HEAD sürümüyle karşılaştırır. Bir sayı, olumsuzluk ya da koşul değiştiyse işlemeyi durdurur.

```yaml
# .pre-commit-config.yaml
repos:
  - repo: https://github.com/vandrak/turkcelint
    rev: v0.4.0
    hooks:
      - id: turkcelint
```

İçerik bilerek değiştiyse kanca fark bildirir. Bu durumda farkı gözden geçirip işlemeyi `SKIP=turkcelint git commit` ile yapabilirsiniz.

## Kurulum (Rust-first)

### Rust binary (öncelikli, `turkcelint-rs` v0.5.0)

Harici crate yok, ağ/model çağrısı yok; Python betiğiyle `135/135` parite (`0/1/2` çıkış kodu).

```bash
cd rust
cargo build --release --locked
# Windows: target\release\turkcelint-rs.exe
# Linux:   target/release/turkcelint-rs
./target/release/turkcelint-rs examples/kaynak.txt examples/cikti.txt --json
```

Hazır statik binary'ler `v0.5.0` [Releases](https://github.com/vandrak/turkcelint/releases) sayfasında (Windows `x86_64-pc-windows-msvc`, Linux `x86_64-unknown-linux-musl`, `SHA256SUMS.txt`).

### Python CLI / skill (alternatif)

```bash
pipx install git+https://github.com/vandrak/turkcelint
# veya
python skills/turkcelint/scripts/turkcelint.py kaynak.txt cikti.txt
```

Skill kurulumu (Claude Code):

```text
/plugin marketplace add vandrak/turkcelint
/plugin install turkcelint@turkcelint
```

Diğer ortamlar:

```bash
git clone https://github.com/vandrak/turkcelint && cd turkcelint
python kur.py                          # ne yapacağını gösterir
python kur.py --hedef codex --yaz      # ~/.agents/skills altına kopyalar
python kur.py --hepsi --yaz            # makinede bulunan bütün ortamlara
```

`~/.agents/skills` ortak yoldur. Eski bir kopya varsa `~/.turkcelint-yedek/` altına taşınır.

| Ortam | Kurulum | Durum |
|---|---|---|
| Claude Code | `/plugin marketplace add vandrak/turkcelint` sonra `/plugin install turkcelint@turkcelint` | denendi |
| Codex CLI | `python kur.py --hedef codex --yaz` (`~/.agents/skills`) | belgelere göre, denenmedi |
| Gemini CLI | `gemini extensions install https://github.com/vandrak/turkcelint` ya da `python kur.py --yaz` | belgelere göre, denenmedi |
| Antigravity (agy) | `python kur.py --hedef antigravity --yaz` | belgelere göre, denenmedi |
| OpenCode | `python kur.py --hedef opencode --yaz` | belgelere göre, denenmedi |
| Hermes Agent | `python kur.py --hedef hermes --yaz` | belgelere göre, denenmedi |
| Cursor | `python kur.py --hedef cursor --yaz` | belgelere göre, denenmedi |
| Amp, Goose, Qwen Code, Factory Droid, Windsurf/Devin, Roo, Kilo | `python kur.py --yaz` | belgelere göre, denenmedi |
| GitHub Copilot | `python kur.py --hedef copilot --yaz` | belgelere göre, denenmedi |
| Cline | `python kur.py --hedef cline --yaz` | belgelere göre, denenmedi |
| Kiro | `python kur.py --hedef kiro --yaz` (Kiro CLI 3.7.1+ `~/.agents/skills` da okur) | belgelere göre, denenmedi |
| Aider ve skill okumayan araçlar | Komut satırı aracı + talimat dosyasına bir satır | elle |

"Belgelere göre" satırları ortamların Aralık 2026 belgelerine dayanır; bu sürümde o ortamlarda çalıştırılmadı. Sorun görürseniz issue açın.

### Yapay zekâ ajanınla kur

Aşağıdaki metni ajanınıza (Claude Code, Codex, Gemini CLI, Cursor…) olduğu gibi yapıştırın:

```text
https://github.com/vandrak/turkcelint deposundaki turkcelint aracını bu makineye kur (Rust-first).
1. Rust binary (öncelikli): depoyu klonla, `cd rust && cargo build --release --locked` çalıştır.
   Binary: ./target/release/turkcelint-rs (Windows: .exe). Rust ≥ 1.85 gerekir.
2. Python alternatifi: Claude Code'daysan `claude plugin marketplace add vandrak/turkcelint` ve
   `claude plugin install turkcelint@turkcelint`; başka ortamdaysan `python kur.py` çalıştır, onaylarsam
   `python kur.py --hedef <ad> --yaz` ile kur (claude,codex,gemini,opencode,cursor,agents,hermes,copilot,cline,antigravity,kiro).
3. Doğrula: `turkcelint-rs examples/kaynak.txt examples/cikti.txt` (veya python sürümü) çalıştır; 3 fark görmelisin.
4. Neyi nereye yazdığını ve yedek dosyalarının yolunu bana bildir.
```

Ajanlar için özet: [llms.txt](llms.txt).

## Rust portu (`turkcelint-rs`) — ayrıntılar

`turkcelint-rs` (v0.5.0) birincil çalışma yoludur: `rust/` altında saf `std`, harici crate yok, ağ/model çağrısı yok. Python betiğiyle JSON, CLI metin çıktısı ve çıkış kodu (`0/1/2`) paritesi `rust/tests/parite.py` ile doğrulanır (135/135 vaka, %100); kilit testleri `cargo test` ile çalışır.

```bash
cd rust
cargo build --release --locked
# Windows: target\release\turkcelint-rs.exe
# Linux:   target/release/turkcelint-rs
./target/release/turkcelint-rs examples/kaynak.txt examples/cikti.txt --json
```

Statik binary'ler `v0.5.0` Releases sayfasında indirilebilir: Windows (`+crt-static`, `x86_64-pc-windows-msvc`) ve Linux (`x86_64-unknown-linux-musl`), `SHA256SUMS.txt` ile birlikte.

![Python vs Rust soğuk açılış](docs/img/benchmark-rust.svg)

30 soğuk çalıştırmada Python 3.14 → Rust medyan süre **87,6 → 8,2 ms (10,7x)**.

## Ölçüm

120 elle yazılmış cümle çifti, 31'i ek ve ses değişimi içeren doğru yeniden yazım.

| Küme | Yanlış alarm | Kaçan anlam değişikliği |
|---|---|---|
| Ayar (kurallar buna bakarak düzeltildi) | 1/32 | 0/28 |
| Ayrılmış (hatalarına bakılmadı) | 3/33 | 1/27 |

Çalıştırmak için: `python tests/olc.py`.

Bu sayılar sınırlıdır. Vakaları ve kuralları aynı geliştirme süreci yazdı, bağımsız hakem yok. Cümleler kısa ve tek tek. Gerçek, uzun metinlerdeki oranlar ölçülmedi.

## Sınırlar

- Özne-nesne yer değişimini yakalamaz: "Ali Veli'yi aradı" ile "Veli Ali'yi aradı" aynı görünür.
- Etken-edilgen kaymasını ve zıt anlamlı sözcük değişimini yakalamaz ("arttı" → "azaldı").
- Sınıfları "var / yok" diye karşılaştırır. Metinde iki koşuldan biri düşerse görmeyebilir. Olumsuzluklarda yalnız tek/çift sayısına bakar.
- Cümle başındaki özel adı, kesme imi yoksa tanımaz.
- **"Fark yok", "anlam aynı" demek değildir.** Önemli metni insan okumalıdır.

## Sık Sorulan Sorular

**turkcelint bir AI dedektörü atlatma (humanizer) aracı mı?**
Hayır. Metni "insan gibi göstermek" için yazılmadı. Yeniden yazımda sayı, birim, olumsuzluk, koşul ve kesinlik ifadelerinin korunup korunmadığını denetler.

**Hangi anlam kaymalarını yakalamaz?**
Özne-nesne yer değişimini, etken-edilgen kaymasını ve zıt anlamlı sözcük değişimini. `0` çıkış kodu "denetlenen öğelerde fark bulunmadı" demektir.

**Bir dizindeki bütün dosyaları tek komutla denetleyebilir miyim?**
Evet: `turkcelint kaynak_dizin cikti_dizin`. Aynı göreli yola sahip `.txt` ve `.md` dosyaları eşleştirilir.

**Hangi bağımlılıkları gerektirir?**
Yalnız Python standart kütüphanesi. Harici paket, API anahtarı ya da internet gerekmez. `--git` kipi yerel `git` komutunu çağırır.

## Katkı

"Denenmedi" yazan bir ortamda denediyseniz ya da kilit yanlış sonuç verdiyse [issue formlarından](https://github.com/vandrak/turkcelint/issues/new/choose) birini doldurun. Kod katkısı için [CONTRIBUTING.md](CONTRIBUTING.md) ve [AGENTS.md](AGENTS.md). Akademik çalışmada kullanırsanız atıf bilgisi [CITATION.cff](CITATION.cff)'te.

Türkçe istekleri skill'e yönlendiren istem kancaları için `SKILL.md` içindeki `metadata: turkce-tetik` alanı Türkçe tetik ifadelerini taşır. Alanı tanımayan ajanlar onu yok sayar.

## İlgili projeler

- [turkce-tetik](https://github.com/vandrak/turkce-tetik): Türkçe istekleri uygun skill'e yönlendiren istem kancası. turkcelint, Türkçe tetiklerini `SKILL.md` içindeki `metadata: turkce-tetik` alanında taşır ("metni sadeleştir", "çeviri kokuyor", "anlamı bozmadan yeniden yaz"…). İkisini aynı ajana kurmanız yeterli: turkce-tetik bu isteklerde turkcelint'i önerir, ek ayar gerekmez. turkce-tetik olmadan da turkcelint aynı çalışır; ajan skill'i açıklamasından seçer. Bu alanı öbür ajanlar yok sayar.
- [2gb-vram-llm-orchestrator](https://github.com/vandrak/2gb-vram-llm-orchestrator): 2 GB VRAM'li bir GPU'da yerel modelleri çalıştırma kurulumu. turkcelint model çağırmadığı için yerel modelle yeniden yazılan metni de aynı makinede denetler.
- [hata-hafizasi-agent-memory](https://github.com/vandrak/hata-hafizasi-agent-memory): Ajanlar için yerel hata hafızası: hata, kök neden ve çözümü kaydeder, aynı hata dönünce gösterir.
- [oturum-devir-agent-handoff](https://github.com/vandrak/oturum-devir-agent-handoff): Bir ajan oturumunun kaldığı yerden başka oturumun ya da aracın HANDOFF.md ile devam etmesi.
- [t3-orkestra-multi-agent](https://github.com/vandrak/t3-orkestra-multi-agent): Maliyet bilinçli çok ajanlı orkestrasyon: devir kuralları, yedek zincirleri, plan denetimi, worktree şeritleri.
- [skill-evrim-agent-skills](https://github.com/vandrak/skill-evrim-agent-skills): Kanıttan SKILL.md taslağı çıkarır; belirtim, sır ve bağlantı denetimi yapar, sürümlü paket üretir.
- [bayt-kanitli-re-reverse-engineering](https://github.com/vandrak/bayt-kanitli-re-reverse-engineering): Ajanların tersine mühendislik iddialarını (offset, struct, sağlama toplamı) dosya baytlarıyla doğrular.
- [kisa-video-kurgu-ffmpeg-shorts](https://github.com/vandrak/kisa-video-kurgu-ffmpeg-shorts): ffmpeg ile GPU gerektirmeden dikey kısa video (Shorts, Reels) kurgulayan skill ve CLI.

## Geliştiren

[Süleyman Arif Gürü](https://www.sektorpostasi.com/yazarlar/suleyman-arif-guru/), dijital pazarlama ve SEO uzmanı. Türkçe SEO, yapay zekâ araması ve ölçümleme üzerine yazılarını [Sektör Postası](https://www.sektorpostasi.com/)'nda yayımlıyor; diğer araçları için [github.com/vandrak](https://github.com/vandrak).

## Lisans

[MIT Lisansı](LICENSE) © 2026 vandrak. Kodu ticari projeler dahil özgürce kullanabilir, değiştirebilir ve dağıtabilirsiniz; telif ve lisans bildirimini korumanız yeterli. Yazılım "olduğu gibi", garantisiz sunulur.
