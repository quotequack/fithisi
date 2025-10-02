use rodio::{source::{*,noise::*},OutputStreamBuilder};
const SAMPLE:u32= 48000;
fn main() {
    let m = OutputStreamBuilder::open_default_stream()
        .expect("open default output stream");
    let flavour = 2;
    match flavour {
        1 => {
            let se = Brownian::new(SAMPLE);
            m.mixer().add(se.amplify(0.20));
        },
        2 => {
            let se = Pink::new(SAMPLE);
            m.mixer().add(se.amplify(0.20));
        },
        3 => {
            let se = WhiteGaussian::new(SAMPLE);
            m.mixer().add(se.amplify(0.20));
        },
        4 => {
            let se = Blue::new(SAMPLE);
            m.mixer().add(se.amplify(0.20));
        },
        5 => {
            let se = Violet::new(SAMPLE);
            m.mixer().add(se.amplify(0.20));
        },
        _ => println!("bad noise function input")
    };
    loop {}
}
