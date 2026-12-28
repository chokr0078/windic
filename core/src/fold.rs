//! 찾기 쉽게 제목을 고르게 만든다 — 대소문자·전각·악센트·띄어쓰기·문장 부호의 차이를 없앤다.

use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

pub fn fold(s: &str) -> String {
    if s.is_ascii() {
        let t: String = s.bytes().filter(u8::is_ascii_alphanumeric).map(|b| b.to_ascii_lowercase() as char).collect();
        return if t.is_empty() { s.trim().to_string() } else { t };
    }
    let t: String = s
        .nfkd()
        // 일본어의 탁점·반탁점은 다른 글자를 만들므로 남긴다.
        .filter(|&c| !is_combining_mark(c) || matches!(c, '\u{3099}' | '\u{309A}') || !latin_mark(c))
        .flat_map(char::to_lowercase)
        .nfc()
        .filter(|c| c.is_alphanumeric() || is_combining_mark(*c))
        .collect();
    // 「!?」처럼 부호뿐인 제목은 그대로 두어야 찾을 수 있다.
    if t.is_empty() { s.trim().to_string() } else { t }
}

/// 라틴·그리스·키릴 글자에 붙는 악센트. 인도 문자 따위의 모음 부호는 건드리지 않는다.
fn latin_mark(c: char) -> bool {
    matches!(c, '\u{0300}'..='\u{036F}')
}

/// mdd 안의 자료 이름. 대소문자와 빗금 방향을 맞춘다.
pub fn fold_path(s: &str) -> String {
    s.trim_start_matches(['\\', '/', '.']).replace('/', "\\").to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds() {
        assert_eq!(fold("Café au-lait"), "cafeaulait");
        assert_eq!(fold("조조 (삼국지)"), "조조삼국지");
        assert_eq!(fold("ＡＢＣ１"), "abc1");
        assert_ne!(fold("がき"), fold("かき"));
        assert_eq!(fold("한글"), fold("\u{1112}\u{1161}\u{11AB}\u{1100}\u{1173}\u{11AF}"));
        assert_eq!(fold("曹操"), "曹操");
        assert_eq!(fold("..."), "...");
        assert_eq!(fold("हिन्दी"), "हिन्दी");
        assert_eq!(fold_path("/Img/A.PNG"), "img\\a.png");
    }
}
