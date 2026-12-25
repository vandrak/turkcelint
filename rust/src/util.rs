//! Düşük seviye Unicode ve tarayıcı yardımcıları (saf std).

pub fn kucult(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        let c = match c {
            'İ' => 'i',
            'I' => 'ı',
            _ => c,
        };
        for l in c.to_lowercase() {
            out.push(l);
        }
    }
    out
}

pub fn is_harf(c: char) -> bool {
    matches!(c, 'a'..='z' | 'ç' | 'ğ' | 'ı' | 'ö' | 'ş' | 'ü' | 'â' | 'î' | 'û')
}

pub fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

pub fn boundary(c: &[char], i: usize) -> bool {
    let prev = if i > 0 { is_word(c[i - 1]) } else { false };
    let cur = if i < c.len() { is_word(c[i]) } else { false };
    prev != cur
}

pub fn starts(c: &[char], i: usize, lit: &str) -> bool {
    let mut j = i;
    for ch in lit.chars() {
        if j >= c.len() || c[j] != ch {
            return false;
        }
        j += 1;
    }
    true
}

pub fn ends_with(c: &[char], lit: &str) -> bool {
    let lit: Vec<char> = lit.chars().collect();
    if c.len() < lit.len() {
        return false;
    }
    c[c.len() - lit.len()..] == lit[..]
}

pub fn lit_len(lit: &str) -> usize {
    lit.chars().count()
}

pub fn word_end(c: &[char], mut i: usize) -> usize {
    while i < c.len() && is_word(c[i]) {
        i += 1;
    }
    i
}

pub fn harf_end(c: &[char], mut i: usize) -> usize {
    while i < c.len() && is_harf(c[i]) {
        i += 1;
    }
    i
}

/// Python str.isupper(): en az bir cased karakter ve tümü büyük harf.
pub fn is_upper(s: &str) -> bool {
    let mut cased = false;
    for c in s.chars() {
        if c.is_lowercase() {
            return false;
        }
        if c.is_uppercase() {
            cased = true;
        }
    }
    cased
}

pub fn rstrip_punct(s: &str) -> String {
    s.trim_end_matches(|c| c == '.' || c == ',' || c == ';').to_string()
}

/// Python duz_sayi: 1.200 -> 1200, 1.200,50 -> 1200.50, 1,5 -> 1.5.
pub fn duz_sayi(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut comma = None;
    for (i, &c) in chars.iter().enumerate() {
        if c == ',' {
            if comma.is_some() {
                return replace_comma(s);
            }
            comma = Some(i);
        }
    }
    let (mant, frac) = match comma {
        Some(i) => (&chars[..i], Some(&chars[i + 1..])),
        None => (&chars[..], None),
    };
    let ok_frac = match frac {
        Some(f) => !f.is_empty() && f.iter().all(|c| c.is_ascii_digit()),
        None => true,
    };
    let mut ok = ok_frac;
    if ok {
        // \d{1,3}(?:\.\d{3})+
        let mut dot_parts: Vec<Vec<char>> = Vec::new();
        let mut cur: Vec<char> = Vec::new();
        for &c in mant {
            if c == '.' {
                dot_parts.push(std::mem::take(&mut cur));
            } else {
                cur.push(c);
            }
        }
        dot_parts.push(cur);
        if dot_parts.len() >= 2 {
            let first = &dot_parts[0];
            if first.is_empty() || first.len() > 3 || !first.iter().all(|c| c.is_ascii_digit()) {
                ok = false;
            }
            for p in &dot_parts[1..] {
                if p.len() != 3 || !p.iter().all(|c| c.is_ascii_digit()) {
                    ok = false;
                }
            }
        } else {
            ok = false;
        }
    }
    if ok {
        let mut out = String::new();
        for p in mant {
            if *p != '.' {
                out.push(*p);
            }
        }
        if let Some(f) = frac {
            out.push('.');
            for c in f {
                out.push(*c);
            }
        }
        out
    } else {
        replace_comma(s)
    }
}

fn replace_comma(s: &str) -> String {
    s.chars().map(|c| if c == ',' { '.' } else { c }).collect()
}

/// Decimal(duz_sayi(num)) * 10^k; tam sayıysa ondalık string, değilse None.
pub fn carpan_deger(num: &str, carpan: &str) -> Option<String> {
    let k: usize = match carpan {
        "bin" => 3,
        "milyon" => 6,
        "milyar" => 9,
        _ => return None,
    };
    let d = duz_sayi(num);
    let parts: Vec<&str> = d.split('.').collect();
    if parts.is_empty() || parts.len() > 2 {
        return None;
    }
    let intp = parts[0];
    if intp.is_empty() || !intp.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let frac = if parts.len() == 2 { parts[1] } else { "" };
    if !frac.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mut digits = intp.to_string();
    if frac.len() <= k {
        digits.push_str(frac);
        for _ in frac.len()..k {
            digits.push('0');
        }
    } else {
        digits.push_str(&frac[..k]);
        if frac[k..].bytes().any(|b| b != b'0') {
            return None;
        }
    }
    let trimmed = digits.trim_start_matches('0');
    Some(if trimmed.is_empty() { "0".to_string() } else { trimmed.to_string() })
}

pub fn sembol_ac(s: &str) -> String {
    let c: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < c.len() {
        let sym = match c[i] {
            '₺' => Some("TL"),
            '$' => Some("USD"),
            '€' => Some("EUR"),
            _ => None,
        };
        if let Some(code) = sym {
            let mut j = i + 1;
            if j < c.len() && c[j].is_whitespace() {
                j += 1;
            }
            let st = j;
            if j < c.len() && c[j].is_ascii_digit() {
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
                let num: String = c[st..j].iter().collect();
                out.push_str(&num);
                out.push(' ');
                out.push_str(code);
                i = j;
                continue;
            }
        }
        out.push(c[i]);
        i += 1;
    }
    out
}

pub fn find_kod(s: &str) -> Vec<String> {
    let c: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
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
                out.push(c[i..j + 3].iter().collect());
                i = j + 3;
            } else {
                i += 1;
            }
        } else if c[i] == '`' {
            let mut j = i + 1;
            while j < c.len() && c[j] != '`' && c[j] != '\n' {
                j += 1;
            }
            if j < c.len() && c[j] == '`' && j > i + 1 {
                out.push(c[i..=j].iter().collect());
                i = j + 1;
            } else {
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    out
}

pub fn find_url(s: &str) -> Vec<String> {
    let c: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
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
            out.push(c[i..j].iter().collect());
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

pub fn bosluk_sil(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Python metin modu gibi CRLF/CR -> LF.
pub fn lf_yap(s: &str) -> String {
    s.replace("\r\n", "\n").replace('\r', "\n")
}
