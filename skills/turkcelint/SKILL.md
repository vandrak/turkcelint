---
name: turkcelint
description: Türkçe metni sadeleştirip doğallaştırır, sonra sayı, tarih, olumsuzluk, koşul, zorunluluk ve kesinlik gibi anlam taşıyan öğelerin korunduğunu bir betikle denetler. Kullanıcı "metni düzelt", "sadeleştir", "doğal Türkçe yap", "çeviri kokuyor", "anlamı bozmadan yeniden yaz" dediğinde veya Türkçe bir metnin yeniden yazımını istediğinde kullan.
license: MIT
metadata:
  version: "0.4.0"
  turkce-tetik: "metni sadeleştir; metni düzelt; doğal türkçe yap; çeviri kokuyor; anlamı bozmadan yeniden yaz; türkçesini düzelt; metni doğallaştır"
---

# turkcelint

Türkçe metni yeniden yaz, sonra neyin değiştiğini ölç.

## Akış

1. Kaynak metni olduğu gibi geçici bir dosyaya kaydet (UTF-8).
2. Aşağıdaki kurallarla yeniden yaz, sonucu ikinci bir dosyaya kaydet.
3. Bu skill'in klasöründeki betiği çalıştır:
   `python scripts/turkcelint.py kaynak.txt cikti.txt --json`
   (`python` yoksa `python3` veya Windows'ta `py -3`. `turkcelint` komutu kuruluysa
   `turkcelint kaynak.txt cikti.txt --json` de olur.)
4. Çıkış kodu 1 ise `farklar` listesindeki her farkı incele ve metni onar. En fazla 2 onarım dene.
5. Kalan fark varsa metni teslim ederken farkları ve nedenlerini kullanıcıya açıkça yaz.
6. `uyarılar` tek başına onarım gerektirmez; anlam kaybı var mı diye bir kez bak.

Birden çok dosya varsa iki dizini ver (`python scripts/turkcelint.py kaynak_dizin cikti_dizin --json`): aynı adlı `.txt` ve `.md` dosyaları çift çift denetlenir. Metin bir git deposundaysa `--git dosya.md` dosyayı son işlemedeki sürümüyle karşılaştırır.

Betik çalıştırılamıyorsa "anlam kilidi çalışmadı" de. Denetlenmiş gibi davranma.

Farkı gizlemek için metne yapay sözcük ekleme. Kullanıcının istediği bir değişiklikten doğan fark onarılmaz, bildirilir.

## Yazım kuralları

**Dokunma:** sayı ve birimler (para birimi simgesi ve `5 bin` / `5.000` yazımı eşdeğer sayılır), tarihler, adlar, bağlantılar, kod, tırnak içindeki alıntılar, hukuki ve teknik terimler.

**Anlam gücünü koru:** "olabilir" "olur" olmaz. "Gerekir" "önerilir" olmaz. "Çoğu" "hepsi" olmaz.

**Sadeleştir:**
- Cümle başına tek fikir. Uzun ortaç zincirini iki cümleye böl.
- Ad öbeği yerine fiil: "kontrol işlemini gerçekleştirmek" → "denetlemek".
- Özne belliyse edilgen yerine etken: "tarafımızca incelenmiştir" → "inceledik".
- Dolguyu at: "bu noktada", "söz konusu", "ifade etmek gerekir ki".
- Gereksiz "bir", "bu", "onun" gibi zamir ve belirteçleri çıkar.

**Çeviri kalıplarını düzelt:** "bir fark yaratmak" yerine "etkilemek". "X'e sahiptir" yerine "X'i var". "Aynı zamanda" yığınını azalt.

**Yapay metin alışkanlıklarını at:** boş giriş ve kapanış cümleleri, her paragrafta üçlü sıralama, abartılı sıfatlar.

**Noktalama:**
- "ama", "ancak", "fakat"tan önce virgül koyma: "Plan hazırdı ancak aksadı."
- Uzun çizgi (—) ve noktalı virgül yerine virgül kullan ya da cümleyi böl.

**Onarırken yeni kalıp üretme:**
- Bir kalıbı silince açılan yeri her cümlede aynı dolgu zarfıyla kapatma. Zarfa gerek yoksa fiil tek başına kalsın.
- Karşıtlıkla kurulmuş bir yapıyı başka bir karşıtlıkla değiştirme: "X değil, Y" yerine yalnız Y'yi söyle.
- Ortaç zincirini kısaltırken bu kez adın önüne yığma; ad öbeği uzuyorsa cümleyi ikiye böl.

**Aşırı düzeltme yapma:**
- Konuşma dilinde yerleşmiş kısa ve devrik cümleleri düzeltme ("Dosyayı at bana", "Toplantıya ben girerim").
- Günlük dilde yaşayan yabancı kökenli sözcükleri (proje, kampanya, teknoloji) uydurma karşılıklarla değiştirme.
- Resmi ya da teknik metne samimiyet katmak için okura seslenen klişe ("Hadi başlayalım") ekleme.

Metnin tonunu koru: resmi metin resmi, sohbet metni sohbet kalır.

## Sınır

Betik sözcük ve ek düzeyinde bakar. Özne-nesne yer değişimini ve etken-edilgen kaymasını güvenilir yakalayamaz. "Fark yok" sonucu "anlam aynı" demek değildir; bu ikisini kendin de oku.
