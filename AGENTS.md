# AGENTS.md

Bu dosya bu depoda **değişiklik yapan** ajanlar ve katkıcılar içindir. turkcelint'i kullanmak için [README.md](README.md) yeterli.

## Yapı

- `skills/turkcelint/SKILL.md`: ajan talimatı. `metadata.turkce-tetik` alanı turkce-tetik'in okuduğu Türkçe tetik ifadelerini taşır (`;` ile ayrık).
- `skills/turkcelint/scripts/turkcelint.py`: anlam kilidi. Tek dosya, yalnız standart kütüphane.
- `.pre-commit-hooks.yaml`: pre-commit kancası (`turkcelint --git`).
- `kur.py`: skill'i ajan klasörlerine kopyalar. `--yaz` verilmezse yalnız gösterir.
- `tests/`: `test_kilit.py` birim testleri, `vakalar.txt` örnek vakalar, `olc.py` ölçüm betiği.
- `examples/`: README'deki demo için kaynak ve çıktı metinleri.
- `.claude-plugin/`, `gemini-extension.json`, `pyproject.toml`: dağıtım tanımları.

## Komutlar

```bash
python -m unittest discover -s tests       # testler
python tests/olc.py                         # vakalar.txt üzerinde ölçüm
python skills/turkcelint/scripts/turkcelint.py examples/kaynak.txt examples/cikti.txt   # 3 fark, çıkış 1
```

## Kurallar

- Bağımlılık eklemeyin. Betik Python 3.8 ile çalışmalı.
- Betik ağa çıkmaz, model çağırmaz, metni kaydetmez. Bu sözü bozan değişiklik kabul edilmez.
- Yeni bir kural eklerken `tests/vakalar.txt`'e hem yakalaması gereken hem yakalamaması gereken bir vaka ekleyin.
- Sürüm şu yerlerde aynı tutulur: `pyproject.toml`, `.claude-plugin/plugin.json`, `.claude-plugin/marketplace.json`, `gemini-extension.json`, `CITATION.cff`, `SKILL.md` metadata, betikteki `__version__`. `CHANGELOG.md`'ye satır ekleyin.
- `README.md` (Türkçe) ve `README.en.md` (İngilizce) birlikte güncellenir.
- Türkçe metinlerde çeviri kalıbı ve uzun çizgi kullanmayın; projenin kendi kurallarına (`SKILL.md`) uyun.
- Depoya `GEMINI.md` eklemeyin: Gemini CLI uzantının kökündeki bu dosyayı kullanıcının bağlamına yükler.
