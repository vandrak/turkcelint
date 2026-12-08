# Değişiklikler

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
- SKILL.md'ye noktalama, "onarırken yeni kalıp üretme" ve "aşırı düzeltme yapma" kuralları eklendi (kaynaklar README'de).
- Denetim kuralları değişmedi; ölçüm sonuçları aynı.

## 0.2.0 — 2026-12-08

- Claude Code eklentisi olarak kurulabilir: `/plugin install turkcelint --marketplace vandrak/turkcelint`.
- Denetim kuralları değişmedi.

## 0.1.0

- İlk sürüm.
