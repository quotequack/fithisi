use std::{sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex}, thread, time::Duration};
use rodio::{source::{noise::*, *}, OutputStreamBuilder};
use inputbot::KeybdKey::*;

const SAMPLE:u32= 48000;

fn main() {
    let flavour= Arc::new(Mutex::new(1));
    let running = Arc::new(AtomicBool::new(false));
    // CapsLockKey.bind(move || {
    //     let running = running.clone();
    //     let flavour = flavour.clone();
        F2Key.bind(move || {
            while !CapsLockKey.is_toggled() {
                return;
            }
            let wasrun = running.load(Ordering::SeqCst);
            if !wasrun {
                scnd(running.clone(), flavour.clone());
            } else {
                running.store(false, Ordering::SeqCst);
                thread::sleep(Duration::from_millis(100));
                scnd(running.clone(), flavour.clone());
            }
        });
    // });
    // EscapeKey.bind(move||{
    //     let wasrun = running.load(Ordering::SeqCst);
    //     if !wasrun {
    //         scnd(running.clone(), flavour.clone());
    //     } else {
    //         running.store(false, Ordering::SeqCst);
    //         thread::sleep(Duration::from_millis(100));
    //         scnd(running.clone(), flavour.clone());
    //     }
    // });
    inputbot::handle_input_events();
}

fn scnd(runflag:Arc<AtomicBool>, taste:Arc<Mutex<i32>>) {
    runflag.store(true, Ordering::SeqCst);
    let mut m = OutputStreamBuilder::open_default_stream()
        .expect("OH GOD");
    m.log_on_drop(false);
    let mut tasty = taste.lock().unwrap();
    match *tasty {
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
    *tasty += 1;
    if *tasty > 5 {
        *tasty = 1;
    }
    let runwait = runflag.clone();
    while runwait.load(Ordering::SeqCst) {
        thread::sleep(Duration::from_millis(50));
    }
}