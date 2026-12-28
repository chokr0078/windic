//! 여러 판의 작은 사전을 직접 만들어 읽어 본다. 만든 파일은 `target/tmp/formats` 에 남겨 다른 도구로도 비교한다.

use windic_core::dict::Dict;
use windic_core::mdict::Mdict;
use windic_core::Error;
use encoding_rs::Encoding;
use flate2::{write::ZlibEncoder, Compression};
use ripemd::{Digest, Ripemd128};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy)]
struct Kind {
    wide: bool,
    enc: &'static str,
    pack: u8,
    hide: bool,
    mdd: bool,
    /// 내용 블록의 크기. 작으면 항목이 두 블록에 걸친다.
    cut: usize,
}

const V2: Kind = Kind { wide: true, enc: "UTF-8", pack: 2, hide: false, mdd: false, cut: 1 << 20 };

fn encode(s: &str, enc: &str) -> Vec<u8> {
    match enc {
        "UTF-16" => s.encode_utf16().flat_map(u16::to_le_bytes).collect(),
        e => Encoding::for_label(e.as_bytes()).unwrap().encode(s).0.into_owned(),
    }
}

fn block(data: &[u8], pack: u8) -> Vec<u8> {
    let mut v = vec![pack, 0, 0, 0];
    v.extend(adler2::adler32_slice(data).to_be_bytes());
    match pack {
        0 => v.extend(data),
        1 => v.extend(lzokay_native::compress(data).unwrap()),
        _ => {
            let mut z = ZlibEncoder::new(v, Compression::default());
            z.write_all(data).unwrap();
            return z.finish().unwrap();
        }
    }
    v
}

fn write(path: &Path, items: &[(String, Vec<u8>)], k: Kind, attrs: &str) {
    let num = |n: usize| if k.wide { (n as u64).to_be_bytes().to_vec() } else { (n as u32).to_be_bytes().to_vec() };
    let enc = if k.mdd { "UTF-16" } else { k.enc };
    let end: &[u8] = if enc == "UTF-16" { &[0, 0] } else { &[0] };
    let unit = end.len();
    let tag = if k.mdd { "Library_Data" } else { "Dictionary" };
    let ver = if k.wide { "2.0" } else { "1.2" };
    let head = format!(
        "<{tag} GeneratedByEngineVersion=\"{ver}\" RequiredEngineVersion=\"{ver}\" Encrypted=\"{}\" Encoding=\"{}\" Format=\"Html\" {attrs}/>\r\n\0",
        if k.hide { "2" } else { "No" },
        if k.mdd { "" } else { k.enc }
    );
    let head = encode(&head, "UTF-16");
    let mut f = (head.len() as u32).to_be_bytes().to_vec();
    f.extend(&head);
    f.extend(adler2::adler32_slice(&head).to_le_bytes());

    // 제목 블록 — 7개씩
    let (mut info, mut keys, mut blocks, mut off) = (Vec::new(), Vec::new(), 0, 0usize);
    for part in items.chunks(7) {
        let mut b = Vec::new();
        for (key, data) in part {
            b.extend(num(off));
            b.extend(encode(key, enc));
            b.extend(end);
            off += data.len();
        }
        info.extend(num(part.len()));
        for key in [&part[0].0, &part[part.len() - 1].0] {
            let e = encode(key, enc);
            if k.wide {
                info.extend(((e.len() / unit) as u16).to_be_bytes());
                info.extend(&e);
                info.extend(end);
            } else {
                info.push((e.len() / unit) as u8);
                info.extend(&e);
            }
        }
        let p = block(&b, k.pack);
        info.extend(num(p.len()));
        info.extend(num(b.len()));
        keys.extend(p);
        blocks += 1;
    }
    let plain = info.len();
    if k.wide {
        info = block(&info, 2);
        if k.hide {
            let mut h = Ripemd128::new();
            h.update(&info[4..8]);
            h.update(0x3695u32.to_le_bytes());
            let key = h.finalize();
            let mut prev = 0x36u8;
            for (i, x) in info[8..].iter_mut().enumerate() {
                *x = (*x ^ prev ^ i as u8 ^ key[i % 16]).rotate_left(4);
                prev = *x;
            }
        }
    }
    let mut sizes = [num(blocks), num(items.len())].concat();
    if k.wide {
        sizes.extend(num(plain));
    }
    sizes.extend(num(info.len()));
    sizes.extend(num(keys.len()));
    f.extend(&sizes);
    if k.wide {
        f.extend(adler2::adler32_slice(&sizes).to_be_bytes());
    }
    f.extend(info);
    f.extend(keys);

    // 내용 블록 — 항목 경계와 상관없이 자른다.
    let all: Vec<u8> = items.iter().flat_map(|i| i.1.clone()).collect();
    let (mut list, mut data) = (Vec::new(), Vec::new());
    for b in all.chunks(k.cut) {
        let p = block(b, k.pack);
        list.extend(num(p.len()));
        list.extend(num(b.len()));
        data.extend(p);
    }
    for n in [all.len().div_ceil(k.cut), items.len(), list.len(), data.len()] {
        f.extend(num(n));
    }
    f.extend(list);
    f.extend(data);
    fs::write(path, f).unwrap();
}

fn dir(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join("formats").join(name);
    fs::create_dir_all(&d).unwrap();
    d
}

fn words(k: Kind) -> Vec<(String, Vec<u8>)> {
    let mut v: Vec<(String, String)> = (0..200).map(|i| (format!("word {i:03}"), format!("<b>뜻 {i}</b> {}", "내용 ".repeat(i % 60)))).collect();
    v.push(("삼국지".into(), "<p>三國志</p>".into()));
    v.push(("三国志".into(), "@@@LINK=삼국지\r\n".into()));
    v.push(("Café".into(), "커피집".into()));
    v.push(("same".into(), "가 첫째".into()));
    v.push(("same".into(), "나 둘째".into()));
    v.push(("loop a".into(), "@@@LINK=loop b".into()));
    v.push(("loop b".into(), "@@@LINK=loop a".into()));
    v.sort();
    v.into_iter().map(|(a, b)| (a, [encode(&b, k.enc), encode("\0", k.enc)].concat())).collect()
}

#[test]
fn every_format_reads_the_same() {
    let d = dir("mdx");
    for (name, k) in [
        ("v2", V2),
        ("v2-걸침", Kind { cut: 700, ..V2 }),
        ("v1-걸침", Kind { wide: false, cut: 700, ..V2 }),
        ("v2-hidden", Kind { hide: true, ..V2 }),
        ("v2-lzo", Kind { pack: 1, ..V2 }),
        ("v2-plain", Kind { pack: 0, ..V2 }),
        ("v2-utf16", Kind { enc: "UTF-16", ..V2 }),
        ("v2-gbk", Kind { enc: "GB18030", ..V2 }),
        ("v1", Kind { wide: false, ..V2 }),
        ("v1-lzo-utf16", Kind { wide: false, pack: 1, enc: "UTF-16", ..V2 }),
    ] {
        let p = d.join(format!("{name}.mdx"));
        write(&p, &words(k), k, "Title=\"시험 &amp; 사전\"");
        let x = Dict::open(&p, &d.join("idx")).unwrap_or_else(|e| panic!("{name}: {e}"));
        let html = |w: &str| x.lookup(w).unwrap().into_iter().map(|e| e.html).collect::<Vec<_>>();
        assert_eq!(x.title, "시험 & 사전", "{name}");
        assert_eq!(x.index.len(), 207, "{name}");
        for i in 0..200 {
            assert_eq!(html(&format!("word {i:03}")), [format!("<b>뜻 {i}</b> {}", "내용 ".repeat(i % 60))], "{name}");
        }
        assert_eq!(html("三国志"), ["<p>三國志</p>"], "{name}: 넘겨주기");
        assert_eq!(html("cafe"), ["커피집"], "{name}: 악센트 없이");
        assert_eq!(html("same"), ["가 첫째", "나 둘째"], "{name}: 같은 제목 둘");
        assert!(html("loop a").is_empty(), "{name}: 서로 넘기는 항목");
        assert!(html("없는 말").is_empty());
        assert_eq!(x.index.starting("word19").len(), 10);
        assert_eq!(x.index.containing("ord19", 100).len(), 10);
        assert_eq!(x.index.containing("국지", 100).len(), 1);
    }
}

#[test]
fn resources_and_styles() {
    let d = dir("자료");
    let p = d.join("그림 사전.mdx");
    write(
        &p,
        &[("a".into(), b"`1`head`2`body\0".to_vec()), ("b".into(), b"no `9`style\0".to_vec())],
        V2,
        "StyleSheet=\"1\n&lt;h1&gt;\n&lt;/h1&gt;\n2\n&lt;p&gt;\n&lt;/p&gt;\n\"",
    );
    let big: Vec<u8> = (0..5000u32).map(|i| (i * 7 % 251) as u8).collect();
    let mdd = Kind { mdd: true, cut: 700, ..V2 };
    write(&d.join("그림 사전.mdd"), &[("\\img\\Big.png".into(), big.clone()), ("\\s.css".into(), b"old".to_vec())], mdd, "");
    write(&d.join("그림 사전.1.mdd"), &[("\\소리.mp3".into(), b"mp3".to_vec())], mdd, "");
    fs::write(d.join("s.css"), "new").unwrap();
    fs::write(d.join("비밀.txt"), "x").unwrap();
    let x = Dict::open(&p, &d.join("idx")).unwrap();
    assert!(x.notes.is_empty(), "{:?}", x.notes);
    assert_eq!(x.lookup("a").unwrap()[0].html, "<h1>head</h1><p>body</p>");
    assert_eq!(x.lookup("b").unwrap()[0].html, "no `9`style");
    assert_eq!(x.resource("/img/big.PNG").unwrap(), big);
    assert_eq!(x.resource("소리.mp3").unwrap(), b"mp3");
    assert_eq!(x.resource("s.css").unwrap(), b"new", "옆에 풀어 둔 파일이 먼저");
    for bad in ["비밀.txt", "../자료/s.css", "x/../../자료/s.css", "C:/Windows/x.png", ""] {
        assert!(x.resource(bad).is_none(), "{bad}");
    }
}

/// 어디가 망가져도 멈추거나 죽지 않아야 한다.
#[test]
fn damaged_files_do_not_panic() {
    let d = dir("망가짐");
    let p = d.join("ok.mdx");
    write(&p, &words(V2), V2, "");
    let good = fs::read(&p).unwrap();
    let mut seed = 7u64;
    let mut rnd = |n: usize| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) as usize % n
    };
    for i in 0..400 {
        let mut b = good.clone();
        for _ in 0..1 + rnd(3) {
            // 짜임이 적힌 앞부분을 더 자주 망가뜨린다.
            let at = if rnd(2) == 0 { rnd(b.len()) } else { rnd(900) };
            b[at] = rnd(256) as u8;
        }
        if i % 5 == 0 {
            b.truncate(rnd(good.len()));
        }
        let q = d.join("x.mdx");
        fs::write(&q, &b).unwrap();
        if let Ok(m) = Mdict::open(&q) {
            if let Ok(k) = m.read_keys(|o, k| (o, k.to_string())) {
                for (o, _) in k.into_iter().flatten() {
                    let _ = m.record(o, o.saturating_add(50));
                }
            }
        }
    }
    fs::write(d.join("no.mdx"), "그냥 글입니다. 사전이 아닙니다.".repeat(20)).unwrap();
    assert!(matches!(Mdict::open(&d.join("no.mdx")), Err(Error::Bad(_))));
}

/// ffmpeg 가 만든 스펙스 소리를 풀어 ffmpeg 가 푼 것과 비교한다. ffmpeg 가 없으면 건너뛴다.
#[test]
fn speex_matches_ffmpeg() {
    let d = dir("소리");
    let run = |args: &[&str]| std::process::Command::new("ffmpeg").args(["-hide_banner", "-loglevel", "error", "-y"]).args(args).current_dir(&d).status().is_ok_and(|s| s.success());
    let mut worst = 0f64;
    let tone = "aevalsrc=0.4*sin(2*PI*220*t)*(1+sin(2*PI*3*t))/2+0.1*sin(2*PI*900*t):d=1.5";
    for (rate, ch) in [("8000", "1"), ("16000", "1"), ("16000", "2"), ("32000", "1")] {
        let (spx, raw) = (format!("{rate}-{ch}.spx"), format!("{rate}-{ch}.raw"));
        if !run(&["-f", "lavfi", "-i", tone, "-ar", rate, "-ac", ch, "-c:a", "libspeex", &spx]) {
            eprintln!("ffmpeg(libspeex) 가 없어 건너뜀");
            return;
        }
        assert!(run(&["-c:a", "libspeex", "-i", &spx, "-ac", "1", "-f", "s16le", &raw]));
        let wav = windic_core::speex::to_wav(&fs::read(d.join(&spx)).unwrap()).expect("풀기");
        fs::write(d.join(format!("{rate}-{ch}.wav")), &wav).unwrap();
        assert_eq!(u32::from_le_bytes(wav[24..28].try_into().unwrap()).to_string(), rate);
        let pcm = |b: &[u8]| b.chunks_exact(2).map(|c| i16::from_le_bytes([c[0], c[1]]) as f64).collect::<Vec<_>>();
        let (a, b) = (pcm(&wav[44..]), pcm(&fs::read(d.join(&raw)).unwrap()));
        // 앞뒤로 조금 밀릴 수 있어 가장 잘 겹치는 곳에서 비교한다.
        let diff = (0..1000usize).flat_map(|s| [(s, 0), (0, s)]).map(|(x, y)| {
            let n = a.len().min(b.len()) - 1000;
            a[x..x + n].iter().zip(&b[y..y + n]).map(|(p, q)| (p - q).powi(2)).sum::<f64>() / b[y..y + n].iter().map(|q| q * q).sum::<f64>()
        }).fold(f64::MAX, f64::min);
        println!("{rate} {ch}: 길이 {} / {} 차이 {diff:.6}", a.len(), b.len());
        worst = worst.max(diff);
    }
    // 다듬는 거르개가 달라 똑같지는 않다. 말소리는 귀로 구별하기 어렵다.
    assert!(worst < 0.1, "{worst}");
    assert!(windic_core::speex::to_wav(b"OggS").is_none());
}
