//! 엔진만 시험하는 명령줄.  md <색인 폴더> <mdx> [낱말 | ?앞부분 | *가운데 | @자료 | !all]
use windic_core::{dict::Dict, fold::fold};
use std::io::Write;
use std::time::Instant;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let t = Instant::now();
    let d = match Dict::open(a[1].as_ref(), a[0].as_ref()) {
        Ok(d) => d,
        Err(e) => {
            println!("오류: {e}");
            std::process::exit(1);
        }
    };
    eprintln!("연 시간 {:.2}초 · {} · 제목 {} · 자료 {} {:?}", t.elapsed().as_secs_f64(), d.title, d.index.len(), d.resources(), d.notes);
    for q in &a[2..] {
        let t = Instant::now();
        let mut out = std::io::stdout().lock();
        if let Some(p) = q.strip_prefix('?') {
            let r = d.index.starting(&fold(p));
            let n = r.len();
            for i in r.take(10) {
                let _ = writeln!(out, "{}", d.index.key(i));
            }
            eprintln!("앞부분 {n}개 {:?}", t.elapsed());
        } else if let Some(p) = q.strip_prefix('*') {
            let r = d.index.containing(&fold(p), 1000);
            for &i in r.iter().take(10) {
                let _ = writeln!(out, "{}", d.index.key(i));
            }
            eprintln!("가운데 {}개 {:?}", r.len(), t.elapsed());
        } else if let Some(p) = q.strip_prefix('@') {
            let _ = out.write_all(&d.resource(p).unwrap_or_default());
        } else if let Some(p) = q.strip_prefix('=') {
            // 내용을 그대로 — 항목 사이는 \x02, 낱말 사이는 \x01.
            let v: Vec<String> = d.lookup(p).unwrap_or_default().into_iter().map(|e| e.html).collect();
            let _ = write!(out, "{}\x01\n", v.join("\x02"));
        } else if q == "!all" {
            // 모든 항목을 「제목\t내용」 차례 없이 적는다. 다른 도구와 비교할 때 쓴다.
            for i in 0..d.index.len() {
                for e in d.lookup(d.index.key(i)).unwrap_or_else(|e| panic!("{}: {e}", d.index.key(i))) {
                    let _ = writeln!(out, "{}\t{}\t{}", d.index.key(i), e.key, e.html.replace(['\r', '\n'], " "));
                }
            }
        } else {
            for e in d.lookup(q).unwrap_or_default() {
                let _ = writeln!(out, "[{}] {}", e.key, e.html.chars().take(300).collect::<String>());
            }
            eprintln!("찾기 {:?}", t.elapsed());
        }
    }
}
