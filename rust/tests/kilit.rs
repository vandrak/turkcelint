use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};
use turkcelint_rs::{denetle, VERSION};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_turkcelint-rs")
}

fn turler(k: &str, c: &str) -> Vec<String> {
    denetle(k, c).farklar.into_iter().map(|f| f.tur).collect()
}

fn gecici(ad: &str) -> PathBuf {
    let n = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let d = std::env::temp_dir().join(format!("turkcelint-rs-{}-{}-{}", std::process::id(), n, ad));
    fs::create_dir_all(&d).unwrap();
    d
}

fn calistir(cwd: &Path, args: &[&str]) -> std::process::Output {
    Command::new(bin()).args(args).current_dir(cwd).output().unwrap()
}

#[test]
fn ayni_metin_gecer() {
    assert_eq!(turler("Ücret 5 TL değil.", "Ücret 5 TL değil."), Vec::<String>::new());
}

#[test]
fn sayi_url_kod_olumsuzluk() {
    assert!(turler("3 gün", "4 gün").contains(&"sayı/birim".to_string()));
    assert!(turler("bkz. https://example.com/a", "bkz. https://example.com/b").contains(&"url".to_string()));
    assert!(turler("`ls -a` yazın", "`ls` yazın").contains(&"kod".to_string()));
    assert!(turler("Silinmez.", "Silinir.").contains(&"olumsuzluk".to_string()));
}

#[test]
fn uzunluk_tek_basina_engellemez() {
    let r = denetle("Evet.", "Evet, bunu böyle yapacağız arkadaşlar.");
    assert!(r.gecti);
    assert!(!r.uyarilar.is_empty());
}

#[test]
fn para_simgesi_ve_carpan() {
    assert_eq!(turler("Ücret 500 TL.", "Ücret ₺500."), Vec::<String>::new());
    assert_eq!(turler("Bütçe 1,5 milyon lira.", "Bütçe 1.500.000 TL."), Vec::<String>::new());
    assert!(turler("Ücret 500 TL.", "Ücret $500.").contains(&"sayı/birim".to_string()));
    assert!(turler("5 bin kişi", "5 milyon kişi").contains(&"sayı/birim".to_string()));
}

#[test]
fn alinti_korunur() {
    assert_eq!(turler("Slogan \"hızlı ve ucuz\" idi.", "Slogan “hızlı ve ucuz” idi."), Vec::<String>::new());
    assert!(turler("Slogan \"hızlı ve ucuz\" idi.", "Slogan \"hızlı ve ucuz değil\" idi.").contains(&"alıntı".to_string()));
}

#[test]
fn olumsuzluk_ve_istisna() {
    assert!(turler("Onay almadan başlayın.", "Onay alıp başlayın.").contains(&"olumsuzluk".to_string()));
    assert_eq!(turler("Onay almadan başlamayın.", "Onay olmadan başlamayın."), Vec::<String>::new());
    assert!(turler("Pazar hariç açığız.", "Açığız.").contains(&"istisna".to_string()));
}

#[test]
fn surum() {
    let r = calistir(Path::new("."), &["--version"]);
    assert_eq!(r.status.code(), Some(0));
    let s = String::from_utf8_lossy(&r.stdout);
    assert!(s.starts_with(&format!("turkcelint {}", VERSION)));
    assert!(s.contains("turkcelint 0."));
}

#[test]
fn cikis_kodlari() {
    let d = gecici("cikis");
    let a = d.join("a.txt");
    let b = d.join("b.txt");
    fs::write(&a, "\u{feff}5 gün").unwrap();
    fs::write(&b, "6 gün").unwrap();
    let sa = a.to_str().unwrap();
    let sb = b.to_str().unwrap();
    assert_eq!(calistir(&d, &[sa, sa]).status.code(), Some(0));
    let r = calistir(&d, &[sa, sb, "--json"]);
    assert_eq!(r.status.code(), Some(1));
    let out = String::from_utf8_lossy(&r.stdout);
    assert!(out.contains("\"geçti\": false"));
    let yok = d.join("yok.txt");
    assert_eq!(calistir(&d, &[sa, yok.to_str().unwrap()]).status.code(), Some(2));
    assert_eq!(calistir(&d, &[]).status.code(), Some(2));
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn dizin_modu() {
    let d = gecici("dizin");
    let k = d.join("k");
    let c = d.join("c");
    fs::create_dir_all(k.join("alt")).unwrap();
    fs::create_dir_all(c.join("alt")).unwrap();
    fs::write(k.join("a.md"), "Süre 5 gün.").unwrap();
    fs::write(c.join("a.md"), "Süre 5 gün.").unwrap();
    fs::write(k.join("alt").join("b.txt"), "Süre 5 gün.").unwrap();
    let sk = k.to_str().unwrap();
    let sc = c.to_str().unwrap();
    assert_eq!(calistir(&d, &[sk, sc]).status.code(), Some(1));
    fs::write(c.join("alt").join("b.txt"), "Süre 6 gün.").unwrap();
    let r = calistir(&d, &[sk, sc, "--json"]);
    assert_eq!(r.status.code(), Some(1));
    let out = String::from_utf8_lossy(&r.stdout);
    assert!(out.contains("\"a.md\": {\"geçti\": true"));
    assert!(out.contains("\"alt\\\\b.txt\": {\"geçti\": false"));
    fs::write(c.join("alt").join("b.txt"), "Süre 5 gün.").unwrap();
    assert_eq!(calistir(&d, &[sk, sc]).status.code(), Some(0));
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn git_modu() {
    let d = gecici("git");
    let git = |args: &[&str]| {
        Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
            .args(args)
            .current_dir(&d)
            .output()
    };
    if git(&["--version"]).is_err() {
        let _ = fs::remove_dir_all(&d);
        return;
    }
    if !git(&["init", "-q"]).unwrap().status.success() {
        let _ = fs::remove_dir_all(&d);
        return;
    }
    let dosya = d.join("not.md");
    fs::write(&dosya, "Başvuru 10 gün içinde yapılır.").unwrap();
    assert!(git(&["add", "not.md"]).unwrap().status.success());
    assert!(git(&["commit", "-q", "-m", "ilk"]).unwrap().status.success());
    assert_eq!(calistir(&d, &["--git", "not.md"]).status.code(), Some(0));
    fs::write(&dosya, "Başvuru 20 gün içinde yapılır.").unwrap();
    assert_eq!(calistir(&d, &["--git", "not.md"]).status.code(), Some(1));
    assert_eq!(calistir(&d, &["--git"]).status.code(), Some(2));
    let _ = fs::remove_dir_all(&d);
}
