use rodio::{source::{noise::{WhiteGaussian, Brownian, Pink, Violet, Blue}, *},*};
use rand::{rng, Rng};
use std::{time::Duration,thread::sleep};
const SAMPLE:u32= 48000;

fn main() {
    let m = OutputStreamBuilder::open_default_stream()
        .expect("open default output stream");
    let warm = Brownian::new(SAMPLE);
    let sweet = Pink::new(SAMPLE);
    let pain = Violet::new(SAMPLE);
    let stingy = Blue::new(SAMPLE);
    let sour = WhiteGaussian::new(SAMPLE);
    m.mixer().add(warm.amplify(0.20));
    loop {}
}
