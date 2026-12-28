//! spx2wav <소리.spx> <소리.wav>
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let wav = windic_core::speex::to_wav(&std::fs::read(&a[1]).unwrap()).expect("풀지 못함");
    std::fs::write(&a[2], wav).unwrap();
}
