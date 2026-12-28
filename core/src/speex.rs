//! 오래된 사전의 발음 파일(.spx)은 웹뷰가 틀지 못하므로 wav 로 바꾼다.

use oxideav_speex::{SpeexHeader, SpeexStreamDecoder};

/// 한 발음의 한도(표본 수). 32kHz 로 5분.
const MAX_SAMPLES: usize = 32_000 * 300;

pub fn to_wav(ogg: &[u8]) -> Option<Vec<u8>> {
    let mut packets = packets(ogg)?.into_iter();
    let head = SpeexHeader::parse(&packets.next()?).ok()?;
    let mut dec = SpeexStreamDecoder::for_header(&head).ok()?;
    let rate = dec.output_rate_hz();
    let mut pcm: Vec<i16> = Vec::new();
    // 둘째 묶음은 만든이 설명이고, 덧붙인 앞머리가 더 있을 수 있다.
    for p in packets.skip(1 + head.extra_headers.min(16) as usize) {
        // 두 채널로 녹음한 것도 한 채널로 푼다. 발음을 듣는 데는 충분하다.
        pcm.extend(dec.decode_packet_pcm_i16(&p).ok()?);
        if pcm.len() > MAX_SAMPLES {
            return None;
        }
    }
    let size = pcm.len() as u32 * 2;
    let mut out = Vec::with_capacity(44 + size as usize);
    out.extend(b"RIFF");
    out.extend((36 + size).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(rate.to_le_bytes());
    out.extend((rate * 2).to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend(size.to_le_bytes());
    for s in pcm {
        out.extend(s.to_le_bytes());
    }
    Some(out)
}

/// Ogg 쪽들에서 묶음을 꺼낸다. 끝이 잘린 파일은 있는 데까지 쓴다.
fn packets(mut b: &[u8]) -> Option<Vec<Vec<u8>>> {
    let mut out = Vec::new();
    let mut cur = Vec::new();
    while b.len() >= 27 && b.starts_with(b"OggS") {
        let n = b[26] as usize;
        let Some(sizes) = b.get(27..27 + n) else { break };
        let mut at = 27 + n;
        for &s in sizes {
            let Some(part) = b.get(at..at + s as usize) else { return Some(out) };
            cur.extend_from_slice(part);
            at += s as usize;
            if s < 255 {
                out.push(std::mem::take(&mut cur));
            }
        }
        b = &b[at..];
    }
    (!out.is_empty()).then_some(out)
}
