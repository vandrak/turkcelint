# Katkı

turkcelint'e en çok iki şey yardımcı olur:

1. **Ortam raporu.** README'deki tabloda "belgelere göre, denenmedi" yazan bir ajanda (Codex, Gemini CLI, Antigravity, Cursor…) denediyseniz [ortam raporu](https://github.com/vandrak/turkcelint/issues/new?template=ortam-raporu.yml) açın. Çalıştığı doğrulanan satır "denendi" olur.
2. **Yanlış sonuç örneği.** Kilit gerçek bir anlam farkını kaçırdıysa ya da fark olmayan yerde fark bildirdiyse [yanlış sonuç](https://github.com/vandrak/turkcelint/issues/new?template=yanlis-sonuc.yml) formuyla kaynak ve çıktı metnini paylaşın. Her örnek `tests/vakalar.txt`'e vaka olarak girer.

## Kod katkısı

- Önce [AGENTS.md](AGENTS.md)'yi okuyun: yapı, test komutları, kurallar orada.
- Bağımlılık eklemeyin; betik yalnız standart kütüphaneyle çalışır.
- `python -m unittest discover -s tests` geçmeden çekme isteği açmayın.
- Türkçe ve İngilizce README birlikte güncellenir.

Kodu bir yapay zekâ ajanıyla yazıyorsanız ajana AGENTS.md'yi okutmanız yeterli.

---

## Contributing (English)

The two most useful contributions are an **agent report** (you ran turkcelint on Codex, Gemini CLI, Antigravity, Cursor… and it worked or failed) and a **wrong result example** (the lock missed a real change or flagged a non-change). Both have issue forms. For code, read [AGENTS.md](AGENTS.md), keep it dependency-free, run `python -m unittest discover -s tests`, and update both READMEs.
