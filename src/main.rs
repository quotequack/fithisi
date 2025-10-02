use std::{cell::RefCell, rc::Rc, sync::{atomic::AtomicBool, Arc, Mutex}};

use rodio::{source::{noise::*, *}, OutputStream, OutputStreamBuilder};
use inputbot::KeybdKey::*;
const SAMPLE:u32= 48000;
fn soundgen(m:&OutputStream,flavour:i32) {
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
    println!("made")
}
fn main() {
    let mut flavour= Arc::new(Mutex::new(1));
    let mut taste = Arc::clone(&flavour);
    let m: OutputStream = OutputStreamBuilder::open_default_stream()
    .expect("open default output stream");
    AKey.bind(move || {
        let mut yum = taste.lock().unwrap();
        *yum += 1;
        soundgen(&m, *yum);
        println!("change")
    });
    inputbot::handle_input_events();
}
