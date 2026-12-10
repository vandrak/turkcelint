# Değişiklikler

## 0.4.0 — 2026-12-10

- Para birimi: `₺500`, `500 TL`, `500 lira` aynı sayılır; `$` ve `€` ayrı birim olarak izlenir. `5 bin`, `1,5 milyon` ile `5.000`, `1.500.000` yazımı eşdeğerdir.
- Alıntı koruma: çift tırnak, eğik tırnak ve « » içindeki metin değişirse `alıntı` farkı bildirilir.
- Olumsuzluk kapsamı genişledi: `-madan/-meden`, `-maksızın/-meksizin`, `hiç`. Yeni `istisna` sınıfı: `hariç`, `dışında`, `haricinde`.
- Toplu mod: iki dizin verilince aynı adlı `.txt` ve `.md` dosyaları çift çift denetlenir; çıktıda karşılığı olmayan dosya fark sayılır.
- `--git DOSYA...`: dosyayı son işlemedeki (HEAD) sürümüyle karşılaştırır. `.pre-commit-hooks.yaml` ile pre-commit kancası olarak kullanılır.
- `--renk` terminal çıktısını renklendirir, `--version` sürümü basar.
- `kur.py --hedef` codex, gemini, opencode, cursor gibi adları kabul eder (hepsi `~/.agents/skills`).
- Ölçüm vakaları 110'dan 120'ye çıktı; ayrılmış kümede yanlış alarm 3/33, kaçan 1/27.
- README (TR, EN), SKILL.md, örnek görseller ve paylaşım önizlemesi yeni özelliklere göre yenilendi.

## 0.3.2 — 2026-12-08

- SKILL.md Türkçe tetiklerini `metadata: turkce-tetik` alanında taşır; turkce-tetik 0.4 ile birlikte kurulunca ek ayar gerekmeden önerilir. Alan Agent Skills standardında; öbür ajanlar yok sayar.
- README: turkce-tetik ile birlikte ve ayrı kullanım.

## 0.3.1 — 2026-12-08

- SKILL.md'deki "onarırken yeni kalıp üretme" ve "aşırı düzeltme yapma" kuralları yeni örneklerle yeniden yazıldı.
- README: lisans bölümü tam MIT bildirimi, ilgili projeler bölümü.

## 0.3.0 — 2026-12-08

- Yalnız Claude Code değil, SKILL.md okuyan bütün ajan ortamları için: `kur.py` skill'i ortak `~/.agents/skills` yoluna (Codex, Gemini CLI, OpenCode, Cursor, Amp, Goose, Qwen Code, Factory Droid, Windsurf/Devin, Roo, Kilo, Kiro CLI) ya da ortama özgü klasöre (Hermes, Copilot, Cline, Antigravity, Kiro) kopyalar. Varsayılan kuru çalışmadır; eski kopya skill klasörünün dışına yedeklenir.
- Gemini CLI uzantısı olarak kurulabilir (`gemini-extension.json`).
- Komut satırı aracı paketlendi: `pipx install git+https://github.com/vandrak/turkcelint` ya da `uvx --from git+… turkcelint`.
- Betiğin adı `kilit.py` → `turkcelint.py` (kurulu komutla çakışmasın diye). Kullanım aynı.
- SKILL.md'ye noktalama, "onarırken yeni kalıp üretme" ve "aşırı düzeltme yapma" kuralları eklendi.
- Denetim kuralları değişmedi; ölçüm sonuçları aynı.

## 0.2.0 — 2026-12-08

- Claude Code eklentisi olarak kurulabilir: `/plugin install turkcelint --marketplace vandrak/turkcelint`.
- Denetim kuralları değişmedi.

## 0.1.0

- İlk sürüm.
