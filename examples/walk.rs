use rom::{home::player::{Choice::*, Player, Symbols}, libretro::{Console, core_path}};
use std::path::Path;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let rom = std::fs::read("target/home/walkhome.gb").unwrap();
    let s = Symbols::load(Path::new("target/home/home.sym")).unwrap();
    let c = Console::start(&core_path(&a[1]).unwrap(), &rom, None).unwrap();
    let mut p = Player::new(c, &s);
    p.shots = Some("target/home/shots".into());
    let say = |p: &Player, t: &str| println!("{t}: frame {} x {} late {} vbl {} kept {:?} cards {:?}", p.c.frame, p.word("wX"), p.word("wLate"), p.byte("wMaxVBlank"), p.bytes("wKept", 6), p.bytes("wCards", 3));
    p.trace = true;
    p.begin(true); say(&p, "ferry");
    p.greet(140, Keep); p.greet(304, LetGo); say(&p, "stones"); p.shot("w1");
    p.greet(440, Keep); p.shot("w2"); p.sit(648, LetGo); say(&p, "moon"); p.go_on(false);
    say(&p, "reeds"); p.shot("w3"); p.sit(256, Keep); say(&p, "lights"); p.shot("w4"); p.greet(430, LetGo); say(&p, "frogs"); p.shot("w5"); p.greet(828, LetGo); say(&p, "boat"); p.go_on(false);
    say(&p, "halt"); p.sit(256, LetGo); say(&p, "mitten"); p.shot("w6");
    p.walk_to(480, false); p.hold(0, 100); p.shot("w7"); p.hold(256, 3); p.talk(Keep); say(&p, "train"); p.greet(645, Keep); p.greet(724, LetGo); say(&p, "lamp"); p.shot("w8"); p.go_on(false);
    say(&p, "orchard"); p.greet(250, LetGo); say(&p, "apples"); p.greet(487, Keep); p.greet(624, Keep); say(&p, "bram"); p.shot("w9"); p.greet(752, LetGo); say(&p, "swing"); p.go_on(false);
    say(&p, "hill"); p.greet(276, Keep); p.shot("w10"); p.greet(548, Keep); say(&p, "stars"); p.greet(600, Keep); p.sit(804, LetGo); say(&p, "meteors"); p.greet(920, LetGo); say(&p, "mill"); p.shot("w11"); p.go_on(false);
    say(&p, "house"); p.sit(200, LetGo); p.greet(500, Keep); say(&p, "door"); p.shot("w12");
    p.walk_to(722, false); p.hold(0, 4); say(&p, "end");
    p.talk(Keep); say(&p,"after"); p.until(2000, "title", |p| p.byte("wOver") != 0 || p.byte("wScene") == 6); p.hold(0, 200); p.shot("w13"); say(&p, "title");
}
