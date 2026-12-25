//! Türkçe anlam kilidi: turkcelint.py 0.4.0 portu (saf std).
pub mod util;
use std::collections::{BTreeMap, BTreeSet};
use util::*;

pub const VERSION: &str = "0.4.0";

pub const BIRIMLER: &[&str] = &[
    "saniye", "dakika", "saat", "gün", "hafta", "yıl", "lira", "dolar", "euro", "avro", "eur",
    "kişi", "adet", "karakter", "puan", "yaş", "kat", "kez", "kere", "kb", "mb", "gb", "tb",
    "ms", "sn", "tl", "usd", "kg", "km", "cm", "ay",
];
pub const AYLAR: &[&str] = &[
    "ocak", "şubat", "mart", "nisan", "mayıs", "haziran", "temmuz", "ağustos", "eylül", "ekim",
    "kasım", "aralık",
];
pub const SAYI_SOZ: &[(&str, &str)] = &[
    ("iki", "2"), ("üç", "3"), ("dört", "4"), ("beş", "5"), ("altı", "6"), ("yedi", "7"),
    ("sekiz", "8"), ("dokuz", "9"), ("on", "10"),
];
pub const OLUMSUZ_DEGIL: &[&str] = &[
    "namaz", "yılmaz", "elmas", "yalnız", "yalnızca", "sessiz", "temel", "zaman", "tamam", "yaman",
    "hemen", "kamera", "gemi",
];

fn yuzde_kucult(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < c.len() {
        if boundary(&c, i) && starts(&c, i, "yüzde") {
            let mut j = i + 5;
            let ws = j;
            while j < c.len() && c[j].is_whitespace() {
                j += 1;
            }
            if j > ws && j < c.len() && c[j].is_ascii_digit() {
                out.push('%');
                out.push(c[j]);
                i = j + 1;
                continue;
            }
        }
        out.push(c[i]);
        i += 1;
    }
    out
}

fn carpan_uygula(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < c.len() {
        if c[i].is_ascii_digit() {
            let mut j = i;
            while j < c.len() && c[j].is_ascii_digit() {
                j += 1;
            }
            while j + 1 < c.len()
                && (c[j] == '.' || c[j] == ',')
                && c[j + 1].is_ascii_digit()
            {
                j += 2;
                while j < c.len() && c[j].is_ascii_digit() {
                    j += 1;
                }
            }
            let num_end = j;
            let mut k = j;
            while k < c.len() && c[k].is_whitespace() {
                k += 1;
            }
            if k > num_end {
                let mut matched: Option<(&str, usize)> = None;
                for w in ["bin", "milyon", "milyar"] {
                    if starts(&c, k, w) {
                        let e = k + lit_len(w);
                        if boundary(&c, e) {
                            matched = Some((w, e));
                            break;
                        }
                    }
                }
                if let Some((w, e)) = matched {
                    let num: String = c[i..num_end].iter().collect();
                    match carpan_deger(&num, w) {
                        Some(v) => out.push_str(&v),
                        None => out.extend(&c[i..e]),
                    }
                    i = e;
                    continue;
                }
            }
        }
        out.push(c[i]);
        i += 1;
    }
    out
}

fn sayi_soz_uygula(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < c.len() {
        if boundary(&c, i) {
            let mut done = false;
            for (w, d) in SAYI_SOZ {
                if starts(&c, i, w) {
                    let e = i + lit_len(w);
                    if boundary(&c, e) {
                        let mut k = e;
                        while k < c.len() && c[k].is_whitespace() {
                            k += 1;
                        }
                        if k > e && k < c.len() && is_harf(c[k]) {
                            out.push_str(d);
                            i = e;
                            done = true;
                            break;
                        }
                    }
                }
            }
            if done {
                continue;
            }
        }
        out.push(c[i]);
        i += 1;
    }
    out
}

pub fn sayilar(metin: &str) -> BTreeMap<String, i64> {
    let mut m = kucult(metin);
    m = yuzde_kucult(&m);
    m = sembol_ac(&m);
    m = carpan_uygula(&m);
    m = sayi_soz_uygula(&m);
    let c: Vec<char> = m.chars().collect();
    let mut counts: BTreeMap<String, i64> = BTreeMap::new();
    let mut i = 0;
    while i < c.len() {
        let mut pos = i;
        let mut pct = false;
        if c[pos] == '%' {
            let mut j = pos + 1;
            if j < c.len() && c[j].is_whitespace() {
                j += 1;
            }
            if j < c.len() && c[j].is_ascii_digit() {
                pct = true;
                pos = j;
            } else {
                i += 1;
                continue;
            }
        }
        if pos >= c.len() || !c[pos].is_ascii_digit() {
            i += 1;
            continue;
        }
        let num_st = pos;
        while pos < c.len() && c[pos].is_ascii_digit() {
            pos += 1;
        }
        while pos + 1 < c.len() && (c[pos] == '.' || c[pos] == ',') && c[pos + 1].is_ascii_digit() {
            pos += 2;
            while pos < c.len() && c[pos].is_ascii_digit() {
                pos += 1;
            }
        }
        let num: String = c[num_st..pos].iter().collect();
        let mut pct3 = false;
        if pos < c.len() && c[pos] == '%' {
            pct3 = true;
            pos += 1;
        } else if pos + 1 < c.len() && c[pos].is_whitespace() && c[pos + 1] == '%' {
            pct3 = true;
            pos += 2;
        }
        let mut soz = String::new();
        let mut k2 = pos;
        while k2 < c.len() && c[k2].is_whitespace() {
            k2 += 1;
        }
        if k2 < c.len() && is_harf(c[k2]) {
            let st = k2;
            while k2 < c.len() && is_harf(c[k2]) {
                k2 += 1;
            }
            soz = c[st..k2].iter().collect();
            pos = k2;
        }
        let deger = format!("{}{}", if pct || pct3 { "%" } else { "" }, duz_sayi(&num));
        let mut birim = "";
        for b in BIRIMLER {
            if soz == *b || (lit_len(b) > 2 && soz.starts_with(b)) {
                birim = b;
                break;
            }
        }
        birim = match birim {
            "lira" => "tl",
            "dolar" => "usd",
            "avro" | "euro" => "eur",
            x => x,
        };
        let mut ay = "";
        for a in AYLAR {
            if soz.starts_with(a) {
                ay = a;
                break;
            }
        }
        let ek = if !birim.is_empty() { birim } else { ay };
        let key = format!("{} {}", deger, ek).trim().to_string();
        *counts.entry(key).or_insert(0) += 1;
        i = pos;
    }
    counts
}

pub fn alintilar(metin: &str) -> BTreeMap<String, i64> {
    let c: Vec<char> = metin.chars().collect();
    let mut out = BTreeMap::new();
    let mut i = 0;
    while i < c.len() {
        let close = match c[i] {
            '“' => Some('”'),
            '"' => Some('"'),
            '«' => Some('»'),
            _ => None,
        };
        if let Some(cl) = close {
            let mut j = i + 1;
            while j < c.len() && c[j] != cl && c[j] != '\n' {
                j += 1;
            }
            if j < c.len() && c[j] == cl && j - (i + 1) >= 3 {
                let ic: String = c[i + 1..j].iter().collect();
                let key = bosluk_sil(&ic);
                *out.entry(key).or_insert(0) += 1;
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    out
}

fn is_letter(c: char) -> bool {
    c.is_alphabetic()
}

fn sozcukleri_isle(seg: &str, adlar: &mut BTreeSet<String>) {
    let c: Vec<char> = seg.chars().collect();
    let mut i = 0;
    let mut wi = 0usize;
    while i < c.len() {
        if is_letter(c[i]) {
            let st = i;
            while i < c.len() && is_letter(c[i]) {
                i += 1;
            }
            let mut end = i;
            if i < c.len() && (c[i] == '\'' || c[i] == '’') {
                let mut j = i + 1;
                if j < c.len() && is_letter(c[j]) {
                    j += 1;
                    while j < c.len() && is_letter(c[j]) {
                        j += 1;
                    }
                    end = j;
                    i = j;
                }
            }
            let s: String = c[st..end].iter().collect();
            let kok: String = s.split(|ch| ch == '\'' || ch == '’').next().unwrap_or("").to_string();
            let kokc: Vec<char> = kok.chars().collect();
            let kisaltma = kokc.len() > 1 && is_upper(&kok);
            let ilk_buyuk = kokc.first().map(|x| x.is_uppercase()).unwrap_or(false);
            let kesme = s.contains('\'') || s.contains('’');
            if kisaltma || (ilk_buyuk && (wi > 0 || kesme)) {
                adlar.insert(kucult(&kok));
            }
            wi += 1;
        } else {
            i += 1;
        }
    }
}

pub fn ozel_adlar(metin: &str) -> BTreeSet<String> {
    let c: Vec<char> = metin.chars().collect();
    let mut adlar = BTreeSet::new();
    let mut cur = String::new();
    let mut i = 0;
    let flush = |cur: &mut String, adlar: &mut BTreeSet<String>| {
        if !cur.is_empty() {
            sozcukleri_isle(cur, adlar);
            cur.clear();
        }
    };
    while i < c.len() {
        if i > 0 && matches!(c[i - 1], '.' | '!' | '?' | ':') && c[i].is_whitespace() {
            flush(&mut cur, &mut adlar);
            while i < c.len() && c[i].is_whitespace() {
                i += 1;
            }
        } else if c[i] == '\n' {
            flush(&mut cur, &mut adlar);
            while i < c.len() && c[i] == '\n' {
                i += 1;
            }
        } else {
            cur.push(c[i]);
            i += 1;
        }
    }
    flush(&mut cur, &mut adlar);
    for x in ["tl", "usd", "eur"] {
        adlar.remove(x);
    }
    adlar
}

pub fn kelimeler(metin: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let c: Vec<char> = kucult(metin).chars().collect();
    let mut i = 0;
    while i < c.len() {
        if is_letter(c[i]) {
            let st = i;
            while i < c.len() && is_letter(c[i]) {
                i += 1;
            }
            out.insert(c[st..i].iter().collect());
        } else {
            i += 1;
        }
    }
    out
}

pub fn gecer_mi(ad: &str, sozcukler: &BTreeSet<String>) -> bool {
    let cc: Vec<char> = ad.chars().collect();
    let govde: String = if cc.len() > 4 {
        cc[..cc.len() - 1].iter().collect()
    } else {
        ad.to_string()
    };
    sozcukler.iter().any(|s| s.starts_with(&govde))
}

fn neg_b_tail(t: &[char]) -> bool {
    let n = t.len();
    if n >= 3 && t[0] == 'm' && (t[1] == 'a' || t[1] == 'e') && t[2] == 'z' {
        let mut tail: String = t[3..].iter().collect();
        if tail.is_empty()
            || tail == "lar"
            || tail == "ler"
            || tail == "sınız"
            || tail == "siniz"
        {
            return true;
        }
        tail.clear();
        let _ = tail;
    }
    // m[ıiuü]yor[HARF]*
    if n >= 5 && t[0] == 'm' && matches!(t[1], 'ı' | 'i' | 'u' | 'ü') && t[2] == 'y' && t[3] == 'o' && t[4] == 'r' {
        return true;
    }
    // m[ae]d[ıi](m|n|k|nız|niz|lar|ler)?
    if n >= 4 && t[0] == 'm' && (t[1] == 'a' || t[1] == 'e') && t[2] == 'd' && (t[3] == 'ı' || t[3] == 'i') {
        let tail: String = t[4..].iter().collect();
        if tail.is_empty()
            || matches!(tail.as_str(), "m" | "n" | "k" | "nız" | "niz" | "lar" | "ler")
        {
            return true;
        }
    }
    // m[ae]m[ıi]ş[HARF]*
    if n >= 5 && t[0] == 'm' && (t[1] == 'a' || t[1] == 'e') && t[2] == 'm' && (t[3] == 'ı' || t[3] == 'i') && t[4] == 'ş' {
        return true;
    }
    // m[ae]y[ae]c[ae][kğ][HARF]*
    if n >= 7 && t[0] == 'm' && (t[1] == 'a' || t[1] == 'e') && t[2] == 'y' && (t[3] == 'a' || t[3] == 'e') && t[4] == 'c' && (t[5] == 'a' || t[5] == 'e') && (t[6] == 'k' || t[6] == 'ğ') {
        return true;
    }
    // m[ae]m[ae]l[ıi][HARF]*
    if n >= 6 && t[0] == 'm' && (t[1] == 'a' || t[1] == 'e') && t[2] == 'm' && (t[3] == 'a' || t[3] == 'e') && t[4] == 'l' && (t[5] == 'ı' || t[5] == 'i') {
        return true;
    }
    // m[ae]y[ıi]n(ız|iz)?
    if n >= 5 && t[0] == 'm' && (t[1] == 'a' || t[1] == 'e') && t[2] == 'y' && (t[3] == 'ı' || t[3] == 'i') && t[4] == 'n' {
        let tail: String = t[5..].iter().collect();
        if tail.is_empty() || tail == "ız" || tail == "iz" {
            return true;
        }
    }
    // m[ae](den|dan)
    if n == 5 && t[0] == 'm' && (t[1] == 'a' || t[1] == 'e') && t[2] == 'd' && (t[3] == 'a' || t[3] == 'e') && t[4] == 'n' {
        return true;
    }
    // m[ae]ks[ıi]z[ıi]n
    if n == 8 && t[0] == 'm' && (t[1] == 'a' || t[1] == 'e') && t[2] == 'k' && t[3] == 's' && (t[4] == 'ı' || t[4] == 'i') && t[5] == 'z' && (t[6] == 'ı' || t[6] == 'i') && t[7] == 'n' {
        return true;
    }
    false
}

fn neg_suffix_b(run: &[char]) -> bool {
    let n = run.len();
    for k in 1..n {
        if neg_b_tail(&run[k..]) {
            return true;
        }
    }
    false
}

fn neg_suffix_c(run: &[char]) -> bool {
    let n = run.len();
    if n >= 5 {
        let s = &run[n - 3..];
        if s[0] == 's' && matches!(s[1], 'ı' | 'i' | 'u' | 'ü') && s[2] == 'z' && n - 3 >= 2 {
            return true;
        }
    }
    if n >= 6 {
        let s = &run[n - 6..];
        if s[0] == 's' && matches!(s[1], 'ı' | 'i' | 'u' | 'ü') && s[2] == 'z' && s[3] == 'd' && matches!(s[4], 'ı' | 'i') && s[5] == 'r' && n - 6 >= 2 {
            return true;
        }
    }
    false
}

fn match_neg_literal(c: &[char], i: usize) -> Option<usize> {
    for lit in ["değil", "yok", "hiçbir", "hiç", "asla"] {
        if starts(c, i, lit) {
            let e = i + lit_len(lit);
            let j = word_end(c, e);
            return Some(j);
        }
    }
    None
}

pub fn olumsuzluk(metin: &str) -> Vec<String> {
    let m = kucult(metin);
    let c: Vec<char> = m.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        if boundary(&c, i) {
            if let Some(e) = match_neg_literal(&c, i) {
                let s: String = c[i..e].iter().collect();
                if !OLUMSUZ_DEGIL.contains(&s.as_str()) {
                    out.push(s);
                }
                i = e;
                continue;
            }
            if is_harf(c[i]) {
                let e = harf_end(&c, i);
                if boundary(&c, e) {
                    let run: Vec<char> = c[i..e].to_vec();
                    if neg_suffix_b(&run) || neg_suffix_c(&run) {
                        out.push(run.iter().collect());
                        i = e;
                        continue;
                    }
                }
            }
        }
        i += 1;
    }
    out
}

fn collect<F: Fn(&[char], usize) -> Option<usize>>(c: &[char], f: F) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        if let Some(e) = f(c, i) {
            if e > i {
                out.push(c[i..e].iter().collect());
                i = e;
                continue;
            }
        }
        i += 1;
    }
    out
}

enum Alt {
    Lit(&'static str),
    Star(&'static str),
}

fn alt_matches(c: &[char], i: usize, a: &Alt) -> Option<usize> {
    match a {
        Alt::Lit(l) => {
            if starts(c, i, l) {
                let e = i + lit_len(l);
                if boundary(c, e) {
                    return Some(e);
                }
            }
            None
        }
        Alt::Star(l) => {
            if starts(c, i, l) {
                let e = i + lit_len(l);
                return Some(word_end(c, e));
            }
            None
        }
    }
}

fn collect_alts(c: &[char], alts: &[Alt]) -> Vec<String> {
    collect(c, |c, i| {
        if !boundary(c, i) {
            return None;
        }
        for a in alts {
            if let Some(e) = alt_matches(c, i, a) {
                return Some(e);
            }
        }
        None
    })
}

fn ends_any(run: &[char], lits: &[&str]) -> bool {
    for l in lits {
        let lc: Vec<char> = l.chars().collect();
        if run.len() > lc.len() && run[run.len() - lc.len()..] == lc[..] {
            return true;
        }
    }
    false
}

pub fn kosul(c: &[char]) -> Vec<String> {
    collect(c, |c, i| {
        if boundary(c, i) {
            for l in ["eğer", "şayet", "takdirde", "halinde", "durumunda", "ise"] {
                if starts(c, i, l) && boundary(c, i + lit_len(l)) {
                    return Some(i + lit_len(l));
                }
            }
        }
        if i < c.len() && is_harf(c[i]) {
            let e = harf_end(c, i);
            if boundary(c, e) {
                let run = &c[i..e];
                if ends_any(run, &["rsa", "rse", "rsanız", "rseniz", "rsak", "rsek", "diyse", "dıysa"]) {
                    return Some(e);
                }
            }
        }
        None
    })
}

pub fn zorunluluk(c: &[char]) -> Vec<String> {
    collect(c, |c, i| {
        if i < c.len() && is_harf(c[i]) {
            let e = harf_end(c, i);
            if boundary(c, e) {
                let run = &c[i..e];
                let mut ok = ends_any(run, &["malı", "meli"]);
                if !ok {
                    let tails = ["sınız", "siniz", "yız", "yiz", "dır", "dir"];
                    for b in ["malı", "meli"] {
                        for t in tails {
                            let lit = format!("{}{}", b, t);
                            if run.len() > lit_len(&lit) && ends_with(run, &lit) {
                                ok = true;
                            }
                        }
                    }
                }
                if ok {
                    return Some(e);
                }
            }
        }
        if boundary(c, i) {
            if starts(c, i, "gerek") {
                for s in ["ir", "iyor", "li", "lidir"] {
                    if starts(c, i + 5, s) {
                        let e = i + 5 + lit_len(s);
                        if boundary(c, e) {
                            return Some(e);
                        }
                    }
                }
            }
            for l in ["zorunlu", "zorunda", "mecbur"] {
                if starts(c, i, l) {
                    let e = word_end(c, i + lit_len(l));
                    return Some(e);
                }
            }
            for l in ["şart", "lazım"] {
                if starts(c, i, l) && boundary(c, i + lit_len(l)) {
                    return Some(i + lit_len(l));
                }
            }
        }
        if i < c.len() && is_harf(c[i]) {
            let e = harf_end(c, i);
            if boundary(c, e) {
                let run = &c[i..e];
                let mut ok = false;
                for b in ["mayın", "meyin"] {
                    if run.len() > lit_len(b) && ends_with(run, b) {
                        ok = true;
                    }
                    for t in ["ız", "iz"] {
                        let lit = format!("{}{}", b, t);
                        if run.len() > lit_len(&lit) && ends_with(run, &lit) {
                            ok = true;
                        }
                    }
                }
                if ok {
                    return Some(e);
                }
            }
        }
        None
    })
}

fn olasilik_ic(run: &[char]) -> bool {
    let n = run.len();
    for k in 0..n {
        for pre in ["abil", "ebil"] {
            if starts(run, k, pre) {
                let after = k + 4;
                for suf in ["ir", "ecek", "iyor"] {
                    if starts(run, after, suf) {
                        return true;
                    }
                }
            }
        }
    }
    false
}

pub fn olasilik(c: &[char]) -> Vec<String> {
    collect(c, |c, i| {
        if i < c.len() && is_harf(c[i]) {
            let e = harf_end(c, i);
            if olasilik_ic(&c[i..e]) {
                return Some(e);
            }
        }
        if boundary(c, i) {
            for a in [
                Alt::Lit("belki"),
                Alt::Star("muhtemel"),
                Alt::Star("olası"),
                Alt::Lit("sanırım"),
            ] {
                if let Some(e) = alt_matches(c, i, &a) {
                    return Some(e);
                }
            }
        }
        None
    })
}

pub fn kismilik(c: &[char]) -> Vec<String> {
    collect_alts(c, &[
        Alt::Star("bazı"), Alt::Lit("bazen"), Alt::Star("çoğu"), Alt::Lit("genellikle"),
        Alt::Lit("genelde"), Alt::Lit("birçok"), Alt::Lit("kimi"),
    ])
}
pub fn genelleme(c: &[char]) -> Vec<String> {
    collect_alts(c, &[
        Alt::Lit("tüm"), Alt::Lit("bütün"), Alt::Lit("hep"), Alt::Star("hepsi"), Alt::Lit("daima"),
        Alt::Lit("her zaman"), Alt::Lit("her gece"), Alt::Lit("her gün"), Alt::Lit("kesinlikle"),
        Alt::Lit("mutlaka"),
    ])
}
pub fn yaklasiklik(c: &[char]) -> Vec<String> {
    collect_alts(c, &[
        Alt::Lit("yaklaşık"), Alt::Lit("tahminen"), Alt::Lit("aşağı yukarı"), Alt::Lit("civarında"),
    ])
}
pub fn sinirlama(c: &[char]) -> Vec<String> {
    collect_alts(c, &[Alt::Lit("yalnız"), Alt::Lit("yalnızca"), Alt::Lit("sadece")])
}
pub fn karsitlik(c: &[char]) -> Vec<String> {
    collect_alts(c, &[
        Alt::Lit("ama"), Alt::Lit("fakat"), Alt::Lit("ancak"), Alt::Lit("rağmen"), Alt::Lit("karşın"),
        Alt::Lit("aksine"), Alt::Lit("oysa"),
    ])
}
pub fn istisna(c: &[char]) -> Vec<String> {
    collect_alts(c, &[
        Alt::Lit("hariç"), Alt::Lit("haricinde"), Alt::Lit("dışında"), Alt::Lit("dışındaki"),
        Alt::Lit("müstesna"),
    ])
}
pub fn alt_sinir(c: &[char]) -> Vec<String> {
    collect_alts(c, &[Alt::Lit("en az")])
}
pub fn ust_sinir(c: &[char]) -> Vec<String> {
    collect_alts(c, &[Alt::Lit("en fazla"), Alt::Lit("en çok")])
}
pub fn once(c: &[char]) -> Vec<String> {
    collect_alts(c, &[Alt::Lit("önce"), Alt::Lit("öncesinde")])
}
pub fn sonra(c: &[char]) -> Vec<String> {
    collect_alts(c, &[Alt::Lit("sonra"), Alt::Lit("sonrasında")])
}
pub fn brut(c: &[char]) -> Vec<String> {
    collect_alts(c, &[Alt::Lit("brüt")])
}
pub fn net(c: &[char]) -> Vec<String> {
    collect_alts(c, &[Alt::Lit("net")])
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fark {
    pub tur: String,
    pub kaynakta: Vec<String>,
    pub cikti: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sonuc {
    pub gecti: bool,
    pub farklar: Vec<Fark>,
    pub uyarilar: Vec<String>,
}

fn counter_fark(a: &BTreeMap<String, i64>, b: &BTreeMap<String, i64>) -> (Vec<String>, Vec<String>) {
    let mut minus = Vec::new();
    let mut plus = Vec::new();
    for (k, v) in a {
        let d = *v - *b.get(k).unwrap_or(&0);
        for _ in 0..d.max(0) {
            minus.push(k.clone());
        }
    }
    for (k, v) in b {
        let d = *v - *a.get(k).unwrap_or(&0);
        for _ in 0..d.max(0) {
            plus.push(k.clone());
        }
    }
    (minus, plus)
}

fn kod_bosluk(t: &str) -> String {
    let c: Vec<char> = t.chars().collect();
    let mut o = String::new();
    let mut i = 0;
    while i < c.len() {
        if i + 2 < c.len() && c[i] == '`' && c[i + 1] == '`' && c[i + 2] == '`' {
            let mut j = i + 3;
            let mut found = None;
            while j + 2 < c.len() {
                if c[j] == '`' && c[j + 1] == '`' && c[j + 2] == '`' {
                    found = Some(j);
                    break;
                }
                j += 1;
            }
            if let Some(j) = found {
                o.push(' ');
                i = j + 3;
                continue;
            }
            i += 1;
        } else if c[i] == '`' {
            let mut j = i + 1;
            while j < c.len() && c[j] != '`' && c[j] != '\n' {
                j += 1;
            }
            if j < c.len() && c[j] == '`' && j > i + 1 {
                o.push(' ');
                i = j + 1;
                continue;
            }
            i += 1;
        } else {
            o.push(c[i]);
            i += 1;
        }
    }
    o
}

fn url_bosluk(t: &str) -> String {
    let c: Vec<char> = t.chars().collect();
    let mut o = String::new();
    let mut i = 0;
    while i < c.len() {
        let len = if starts(&c, i, "https://") {
            8
        } else if starts(&c, i, "http://") {
            7
        } else if starts(&c, i, "www.") {
            4
        } else {
            0
        };
        if len > 0 {
            let mut j = i + len;
            while j < c.len()
                && !(c[j].is_whitespace() || c[j] == ')' || c[j] == '>' || c[j] == ']')
            {
                j += 1;
            }
            o.push(' ');
            i = j;
        } else {
            o.push(c[i]);
            i += 1;
        }
    }
    o
}

fn python_round(x: f64) -> i64 {
    let f = x.floor();
    let diff = x - f;
    if (diff - 0.5).abs() < 1e-9 {
        let fi = f as i64;
        if fi % 2 == 0 { fi } else { fi + 1 }
    } else {
        x.round() as i64
    }
}

pub fn denetle(kaynak: &str, cikti: &str) -> Sonuc {
    let mut farklar: Vec<Fark> = Vec::new();
    let mut ekle = |tur: &str, a: Vec<String>, b: Vec<String>| {
        farklar.push(Fark { tur: tur.to_string(), kaynakta: a, cikti: b });
    };

    let kod_a: BTreeMap<String, i64> = {
        let mut m = BTreeMap::new();
        for x in find_kod(kaynak) {
            *m.entry(rstrip_punct(&x)).or_insert(0) += 1;
        }
        m
    };
    let kod_b: BTreeMap<String, i64> = {
        let mut m = BTreeMap::new();
        for x in find_kod(cikti) {
            *m.entry(rstrip_punct(&x)).or_insert(0) += 1;
        }
        m
    };
    if kod_a != kod_b {
        let (x, y) = counter_fark(&kod_a, &kod_b);
        ekle("kod", x, y);
    }
    let url_a: BTreeMap<String, i64> = {
        let mut m = BTreeMap::new();
        for x in find_url(kaynak) {
            *m.entry(rstrip_punct(&x)).or_insert(0) += 1;
        }
        m
    };
    let url_b: BTreeMap<String, i64> = {
        let mut m = BTreeMap::new();
        for x in find_url(cikti) {
            *m.entry(rstrip_punct(&x)).or_insert(0) += 1;
        }
        m
    };
    if url_a != url_b {
        let (x, y) = counter_fark(&url_a, &url_b);
        ekle("url", x, y);
    }

    let duz = |t: &str| -> String {
        let k = kod_bosluk(t);
        let u = url_bosluk(&k);
        sembol_ac(&u)
    };
    let duz_k = duz(kaynak);
    let duz_c = duz(cikti);

    let al_k = alintilar(&duz_k);
    let al_c = alintilar(&duz_c);
    if al_k != al_c {
        let (x, y) = counter_fark(&al_k, &al_c);
        ekle("alıntı", x, y);
    }

    let sy_k = sayilar(&duz_k);
    let sy_c = sayilar(&duz_c);
    if sy_k != sy_c {
        let (x, y) = counter_fark(&sy_k, &sy_c);
        ekle("sayı/birim", x, y);
    }

    let soz_k = kelimeler(&duz_k);
    let soz_c = kelimeler(&duz_c);
    let kayip: Vec<String> = ozel_adlar(&duz_k).into_iter().filter(|x| !gecer_mi(x, &soz_c)).collect();
    let yeni: Vec<String> = ozel_adlar(&duz_c).into_iter().filter(|x| !gecer_mi(x, &soz_k)).collect();
    if !kayip.is_empty() || !yeni.is_empty() {
        ekle("özel ad", kayip, yeni);
    }

    let ol_k = olumsuzluk(&duz_k);
    let ol_c = olumsuzluk(&duz_c);
    if ol_k.len() % 2 != ol_c.len() % 2 || ol_k.is_empty() != ol_c.is_empty() {
        ekle("olumsuzluk", ol_k, ol_c);
    }

    let kk: Vec<char> = kucult(&duz_k).chars().collect();
    let cc: Vec<char> = kucult(&duz_c).chars().collect();
    let siniflar: Vec<(&str, fn(&[char]) -> Vec<String>)> = vec![
        ("koşul", kosul),
        ("zorunluluk", zorunluluk),
        ("olasılık", olasilik),
        ("kısmilik", kismilik),
        ("genelleme", genelleme),
        ("yaklaşıklık", yaklasiklik),
        ("sınırlama", sinirlama),
        ("karşıtlık", karsitlik),
        ("istisna", istisna),
        ("alt sınır", alt_sinir),
        ("üst sınır", ust_sinir),
        ("önce", once),
        ("sonra", sonra),
        ("brüt", brut),
        ("net", net),
    ];
    for (ad, f) in siniflar {
        let a = f(&kk);
        let b = f(&cc);
        if a.is_empty() != b.is_empty() {
            ekle(ad, a, b);
        }
    }

    let mut uyarilar = Vec::new();
    let klen = kaynak.trim().chars().count() as f64;
    let clen = cikti.trim().chars().count() as f64;
    let oran = clen / klen.max(1.0);
    if oran < 0.7 || oran > 1.5 {
        let yuzde = python_round((oran - 1.0) * 100.0);
        let isaret = if yuzde >= 0 { "+" } else { "" };
        uyarilar.push(format!("uzunluk %{}{} değişti", isaret, yuzde));
    }
    let cumle = |t: &str| -> usize {
        let c: Vec<char> = t.chars().collect();
        let mut n = 0;
        for i in 0..c.len() {
            if matches!(c[i], '.' | '!' | '?') {
                if i + 1 == c.len() || c[i + 1].is_whitespace() {
                    n += 1;
                }
            }
        }
        n
    };
    let n1 = cumle(kaynak);
    let n2 = cumle(cikti);
    if n1 != n2 {
        uyarilar.push(format!("cümle sayısı {} -> {}", n1, n2));
    }
    Sonuc { gecti: farklar.is_empty(), farklar, uyarilar }
}

pub fn eksik_sonuc(ad: &str) -> Sonuc {
    Sonuc {
        gecti: false,
        farklar: vec![Fark {
            tur: "eksik dosya".to_string(),
            kaynakta: vec![ad.to_string()],
            cikti: vec![],
        }],
        uyarilar: vec![],
    }
}

pub fn json_str(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            '\u{08}' => o.push_str("\\b"),
            '\u{0c}' => o.push_str("\\f"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn json_list(v: &[String]) -> String {
    let items: Vec<String> = v.iter().map(|x| json_str(x)).collect();
    format!("[{}]", items.join(", "))
}

fn json_fark(f: &Fark) -> String {
    format!(
        "{{\"tür\": {}, \"kaynakta\": {}, \"çıktıda\": {}}}",
        json_str(&f.tur),
        json_list(&f.kaynakta),
        json_list(&f.cikti)
    )
}

pub fn sonuc_json(s: &Sonuc, eksik: bool) -> String {
    let farklar: Vec<String> = s.farklar.iter().map(json_fark).collect();
    let fark_str = format!("[{}]", farklar.join(", "));
    let uyari_str = json_list(&s.uyarilar);
    if eksik {
        format!(
            "{{\"geçti\": {}, \"uyarılar\": {}, \"farklar\": {}}}",
            s.gecti, uyari_str, fark_str
        )
    } else {
        format!(
            "{{\"geçti\": {}, \"farklar\": {}, \"uyarılar\": {}}}",
            s.gecti, fark_str, uyari_str
        )
    }
}

pub fn python_repr(s: &str) -> String {
    let quote = if s.contains('\'') && !s.contains('"') { '"' } else { '\'' };
    let mut o = String::new();
    o.push(quote);
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if c == quote => {
                o.push('\\');
                o.push(c);
            }
            c if (c as u32) < 0x20 || (c as u32) == 0x7f => {
                o.push_str(&format!("\\x{:02x}", c as u32));
            }
            c => o.push(c),
        }
    }
    o.push(quote);
    o
}

pub fn list_repr(v: &[String]) -> String {
    let items: Vec<String> = v.iter().map(|x| python_repr(x)).collect();
    format!("[{}]", items.join(", "))
}

pub fn metin_rapor(ad: &str, s: &Sonuc, renk: bool) -> String {
    let boya = |t: String, k: &str| -> String {
        if !renk {
            return t;
        }
        let code = match k {
            "fark" => "\x1b[31m",
            "iyi" => "\x1b[32m",
            "uyari" => "\x1b[33m",
            _ => "",
        };
        format!("{}{}\x1b[0m", code, t)
    };
    let mut satirlar = Vec::new();
    let baslik = format!("Anlam kilidi{}: ", if ad.is_empty() { String::new() } else { format!(" [{}]", ad) });
    if s.gecti {
        satirlar.push(format!("{}{}", baslik, boya("fark yok".to_string(), "iyi")));
    } else {
        satirlar.push(format!("{}{}", baslik, boya(format!("{} fark", s.farklar.len()), "fark")));
    }
    for f in &s.farklar {
        satirlar.push(boya(
            format!("- {}: kaynakta {} | çıktıda {}", f.tur, list_repr(&f.kaynakta), list_repr(&f.cikti)),
            "fark",
        ));
    }
    for u in &s.uyarilar {
        satirlar.push(boya(format!("! {}", u), "uyari"));
    }
    satirlar.join("\n")
}
