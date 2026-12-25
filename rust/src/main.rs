use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use turkcelint_rs::util::lf_yap;
use turkcelint_rs::*;

const UZANTILAR: &[&str] = &[".txt", ".md", ".markdown"];

fn oku(yol: &Path) -> Result<String, String> {
    let bytes = fs::read(yol).map_err(|e| e.to_string())?;
    let bytes = if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) { &bytes[3..] } else { &bytes[..] };
    let s = String::from_utf8(bytes.to_vec()).map_err(|e| e.to_string())?;
    Ok(lf_yap(&s))
}

fn git_eski(yol: &Path) -> Result<Option<String>, String> {
    let name = match yol.file_name().and_then(|x| x.to_str()) {
        Some(n) => n.to_string(),
        None => return Ok(None),
    };
    let parent = match yol.parent() {
        Some(p) if !p.as_os_str().is_empty() => p.to_path_buf(),
        _ => PathBuf::from("."),
    };
    let parent_abs = match fs::canonicalize(&parent) {
        Ok(p) => p,
        Err(_) => return Ok(None),
    };
    let out = Command::new("git")
        .args(["show", &format!("HEAD:./{}", name)])
        .current_dir(&parent_abs)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Ok(None);
    }
    let bytes = out.stdout;
    let bytes = if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) { &bytes[3..] } else { &bytes[..] };
    let s = String::from_utf8(bytes.to_vec()).map_err(|e| e.to_string())?;
    Ok(Some(s))
}

fn topla(kd: &Path, rel: &Path, out: &mut Vec<PathBuf>) {
    let dir = if rel.as_os_str().is_empty() { kd.to_path_buf() } else { kd.join(rel) };
    let rd = match fs::read_dir(&dir) {
        Ok(r) => r,
        Err(_) => return,
    };
    for ent in rd.flatten() {
        let name = ent.file_name();
        let r = rel.join(&name);
        let p = kd.join(&r);
        if p.is_dir() {
            topla(kd, &r, out);
        } else {
            let uz = p.extension().and_then(|x| x.to_str()).map(|x| format!(".{}", x.to_lowercase())).unwrap_or_default();
            if UZANTILAR.contains(&uz.as_str()) {
                out.push(r);
            }
        }
    }
}

fn dizin_ciftleri(kd: &Path, cd: &Path) -> Vec<(String, PathBuf, PathBuf)> {
    let mut rels = Vec::new();
    topla(kd, Path::new(""), &mut rels);
    rels.sort_by_key(|r| r.to_string_lossy().replace('/', "\\").to_lowercase());
    rels.into_iter()
        .map(|r| {
            let ad = r.to_string_lossy().replace('/', "\\");
            let ky = kd.join(&r);
            let cy = cd.join(&r);
            (ad, ky, cy)
        })
        .collect()
}

enum Cift {
    Denetim { ad: String, kaynak: String, cikti: Option<String> },
}

fn yaz_stdout(s: &str) {
    let mut o = std::io::stdout().lock();
    if cfg!(windows) {
        let _ = write!(o, "{}\r\n", s.replace('\n', "\r\n"));
    } else {
        let _ = writeln!(o, "{}", s);
    }
    let _ = o.flush();
}

fn hata(s: &str) -> u8 {
    let mut e = std::io::stderr().lock();
    let msg = format!("okunamadı: {}", s);
    if cfg!(windows) {
        let _ = write!(e, "{}\r\n", msg.replace('\n', "\r\n"));
    } else {
        let _ = writeln!(e, "{}", msg);
    }
    2
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut json = false;
    let mut renk = false;
    let mut git = false;
    let mut yollar: Vec<String> = Vec::new();
    let mut sadece_yol = false;
    for a in &args {
        if !sadece_yol && a == "--" {
            sadece_yol = true;
            continue;
        }
        if !sadece_yol && a.starts_with('-') && a.len() > 1 {
            match a.as_str() {
                "--json" => json = true,
                "--renk" => renk = true,
                "--git" => git = true,
                "--version" => {
                    yaz_stdout(&format!("turkcelint {}", VERSION));
                    return ExitCode::SUCCESS;
                }
                "-h" | "--help" => {
                    yaz_stdout("kullanım: turkcelint-rs [--json] [--renk] [--git] [--version] KAYNAK CIKTI");
                    return ExitCode::SUCCESS;
                }
                _ => {
                    let _ = writeln!(std::io::stderr(), "hata: bilinmeyen seçenek: {}", a);
                    return ExitCode::from(2);
                }
            }
            continue;
        }
        yollar.push(a.clone());
    }

    let mut ciftler: Vec<Cift> = Vec::new();
    if git {
        if yollar.is_empty() {
            return ExitCode::from(hata("--git için en az bir dosya verin"));
        }
        for y in &yollar {
            let p = Path::new(y);
            match git_eski(p) {
                Ok(Some(eski)) => match oku(p) {
                    Ok(yeni) => ciftler.push(Cift::Denetim { ad: y.clone(), kaynak: eski, cikti: Some(yeni) }),
                    Err(e) => return ExitCode::from(hata(&e)),
                },
                Ok(None) => continue,
                Err(e) => return ExitCode::from(hata(&e)),
            }
        }
    } else if yollar.len() == 2 {
        let k = Path::new(&yollar[0]);
        let c = Path::new(&yollar[1]);
        if k.is_dir() && c.is_dir() {
            for (ad, ky, cy) in dizin_ciftleri(k, c) {
                let kaynak = match oku(&ky) {
                    Ok(x) => x,
                    Err(e) => return ExitCode::from(hata(&e)),
                };
                let cikti = if cy.is_file() {
                    match oku(&cy) {
                        Ok(x) => Some(x),
                        Err(e) => return ExitCode::from(hata(&e)),
                    }
                } else {
                    None
                };
                ciftler.push(Cift::Denetim { ad, kaynak, cikti });
            }
        } else {
            let kaynak = match oku(k) {
                Ok(x) => x,
                Err(e) => return ExitCode::from(hata(&e)),
            };
            let cikti = match oku(c) {
                Ok(x) => x,
                Err(e) => return ExitCode::from(hata(&e)),
            };
            ciftler.push(Cift::Denetim { ad: String::new(), kaynak, cikti: Some(cikti) });
        }
    } else {
        return ExitCode::from(hata("KAYNAK ve CIKTI verin (ya da --git DOSYA...)"));
    }

    let mut sonuclar: Vec<(String, Sonuc, bool)> = Vec::new();
    for c in &ciftler {
        let Cift::Denetim { ad, kaynak, cikti } = c;
        match cikti {
            Some(ck) => sonuclar.push((ad.clone(), denetle(kaynak, ck), false)),
            None => sonuclar.push((ad.clone(), eksik_sonuc(ad), true)),
        }
    }
    let gecti = sonuclar.iter().all(|(_, s, _)| s.gecti);

    if json {
        if sonuclar.len() == 1 && sonuclar[0].0.is_empty() {
            let (_, s, e) = &sonuclar[0];
            yaz_stdout(&sonuc_json(s, *e));
        } else {
            let icler: Vec<String> = sonuclar
                .iter()
                .map(|(ad, s, e)| format!("{}: {}", json_str(ad), sonuc_json(s, *e)))
                .collect();
            yaz_stdout(&format!(
                "{{\"geçti\": {}, \"dosyalar\": {{{}}}}}",
                gecti,
                icler.join(", ")
            ));
        }
    } else {
        for (ad, s, _) in &sonuclar {
            yaz_stdout(&metin_rapor(ad, s, renk));
        }
        if sonuclar.len() > 1 {
            let farkli = sonuclar.iter().filter(|(_, s, _)| !s.gecti).count();
            yaz_stdout(&format!("{} dosya, {} dosyada fark", sonuclar.len(), farkli));
        }
    }
    if gecti { ExitCode::SUCCESS } else { ExitCode::from(1) }
}
