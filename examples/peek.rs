use rom::{home::player::{Player, Symbols}, libretro::{Console, core_path}};
use std::path::Path;
// peek CORE SCRIPT: "frames:buttons" list, or "shot:name"
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let rom = std::fs::read("target/home/walkhome.gb").unwrap();
    let s = Symbols::load(Path::new("target/home/home.sym")).unwrap();
    let c = Console::start(&core_path(&a[1]).unwrap(), &rom, None).unwrap();
    let mut p = Player::new(c, &s);
    p.shots = Some("target/home/shots".into());
    for w in a[2].split(',') {
        let (k, v) = w.split_once(':').unwrap();
        if k == "shot" { p.shot(v); println!("{v}: place {} x {} late {} vbl {} state {}", p.byte("wScene"), p.word("wX"), p.word("wLate"), p.byte("wMaxVBlank"), p.byte("wSaveState")); }
        else { p.hold(v.parse().unwrap(), k.parse().unwrap()); }
    }
    println!("rate {} size {:?}", p.c.rate, p.c.size());
}
