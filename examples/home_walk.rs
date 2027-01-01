//! Walk home in a full core and keep pictures of it.
//!
//! cargo run --release --example home_walk -- CORE DIR [EVERY]
//!
//! CORE is a libretro core name such as `sameboy` or `gambatte`. A picture is
//! written every EVERY frames (600 by default) as PPM.
use rom::{
    home::player::{Plan, Player, Symbols},
    libretro::{Console, core_path},
};
use std::path::Path;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 3 {
        eprintln!("usage: home_walk CORE DIR [EVERY]");
        std::process::exit(2);
    }
    let rom = std::fs::read("target/home/walkhome.gb").expect("run `rom home` first");
    let s = Symbols::load(Path::new("target/home/home.sym")).unwrap();
    let Some(core) = core_path(&a[1]) else {
        println!("skipped: no {} core", a[1]);
        return;
    };
    let mut p = Player::new(Console::start(&core, &rom, None).unwrap(), &s);
    p.shots = Some(a[2].clone().into());
    p.every = a.get(3).map_or(600, |v| v.parse().unwrap());
    p.trace = true;
    p.begin(true);
    p.walk_home(&Plan {
        tunes: [1, 1, 1, 2, 1, 1],
        hurry: false,
    });
    println!(
        "home at frame {}, {} frames missed, slowest screen work ended on line {}",
        p.c.frame,
        p.word("wLate"),
        p.byte("wMaxVBlank")
    );
}
