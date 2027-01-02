//! The score, written as note strings and packed into bytes for the driver.
//!
//! Channel text: `o4` octave, `l8` default length, notes `c` to `b` with `+`
//! or `-`, a length and dots, `r` rest, `^` hold, `>` `<` octave, `@n` voice,
//! `[..]n` repeat. Drum channels use `k s h o t w` for the kit. Bars are not
//! checked by the driver, so they are checked here.

pub const QUARTER: u32 = 24;
pub const PHRASE: u32 = QUARTER * 8;

pub struct Song {
    pub id: &'static str,
    /// Beats per minute.
    pub tempo: u32,
    pub parts: [&'static str; 4],
}

/// Voices, matching the table in `sound.asm`.
/// 0 glass, 1 reed, 2 pluck, 3 soft pad, 4 whistle, 5 music box.
pub const SONGS: &[Song] = &[
    Song {
        id: "SONG_TITLE",
        tempo: 84,
        parts: [
            "@0 o4 l4 dgb2 af+d2 egb>d <c2.r >cdec <af+>d2< bag2 g2.r
             [r1]2 dgb2 af+a2 g>edc <b2.r >c<ba>c <baf+a g1 r1",
            "@5 o4 l8 [dgbg]2 [df+af+]2 [egbg]2 [eg>c<g]2 [ea>c<a]2 [df+af+]2 [dgbg]2 [dgbg]2
             [b>dg<b]2 [a>df+<a]2
             [dgbg]2 [df+af+]2 [egbg]2 [dgbg]2 [eg>c<g]2 [df+af+]2 [dgbg]2 [dgbg]2",
            "@0 o2 l2 g>d< f+>d< e b c g a>e< d a g>d< g1 g1 f+1 g>d< f+a eb g>d< c>c< da g>d< g1",
            "[r1]18",
        ],
    },
    Song {
        id: "SONG_FERRY",
        tempo: 96,
        parts: [
            "@1 o4 l8 r4 d4 g4 b4 a4. g f+4 d4 e4 g4 b4. a g2. r4
             >c4. <b a4 e4 >d4. c <b4 g4 a4 b4 g4 e4 f+2. r4
             r4 d4 g4 >d4 c4. <b a4 f+4 g4 >e4 d4 <b4 >c2. r4
             e4. d c4 <a4 b4. a g4 e4 a4 f+4 d4 f+4 g2. r4
             r4 e4 g4 b4 >c4. <b g2 r4 d4 b4 g4 a2. r4
             r4 b4 >e4 d4 c4. <b g4 e4 a4 >c4 e4. d< f+2. r4
             g4. a g4 e4 d4 g4 b2 >c4 <b4 a4 e4 g2. r4
             e4 g4 >c4. <b a4 f+4 d4 f+4 g1 r1",
            "@2 o4 l8 [dgb>d<bgdg]1 [df+a>d<af+df+]1 [egb>e<bgeg]1 [dgb>d<bgdg]1
             [ea>c e c<a e a]1 [dgb>d<bgdg]1 [eg>c e c<g e g]1 [df+a>d<af+df+]1
             [dgb>d<bgdg]1 [df+a>d<af+df+]1 [egb>e<bgeg]1 [eg>c e c<g e g]1
             [ea>c e c<a e a]1 [egb>e<bgeg]1 [df+a>d<af+df+]1 [dgb>d<bgdg]1
             ebgb>e<bgb e>c<g>c e c<g>c< dbgb>d<bgb daf+a>d<af+a
             ebgb>e<bgb e>c<g>c e c<g>c< e>c<a>c e c<a>c< daf+a>d<af+a
             e>c<g>c e c<g>c< dbgb>d<bgb e>c<a>c e c<a>c< ebgb>e<bgb
             [eg>c e c<g e g]1 [df+a>d<af+df+]1 [dgb>d<bgdg]2",
            "@3 o2 l4 g2>d<g f+2>d<f+ e2be g2>d<g a2>e<a g2>d<g c2g c d2a d
             g2>d<g f+2>d<f+ e2be c2gc a2>e<a e2be d2ad g2>d<g
             e2be c2gc g2>d<g d2ad e2be c2gc a2>e<a d2ad
             c2gc g2>d<g a2>e<a e2be c2gc d2ad g2>d<g g2.r4",
            "[h8r8h8h8 h8r8h8r8]16 [h8r8r8h8 h8r8h8r8]15 r1",
        ],
    },
    Song {
        id: "SONG_REEDS",
        tempo: 80,
        parts: [
            "@4 o5 l4 r1 e2.d <b1 r1 r1 g2.a b1 r1 >c2.<b g2e2 a2.g f+1 r1 e2g2 f+2d+2 e1
             g2.e d1 r4dgb b2.a a2.>c< b2a2 g1 r1 e2g2 f+2.a g1 r1 r4ea>c< b2.a g2f+2 e1",
            "@2 o3 l8 [e r b r >e r< b r]4 [c r g r >c r< g r]2 [e r b r >e r< b r]2
             [a r >e r a r e r<]2 [<b r>f+ r b r f+ r]2 [e r b r >e r< b r]2 [<b r>f+ r b r f+ r]1 [e r b r >e4 r4<]1
             [r c r g r >c< r g]2 [r g r >d r g r d<]2 [r a r >e r a r e<]2 [r e r b r >e< r b]2
             [r c r g r >c< r g]1 [r d r a r >d< r a]1 [r e r b r >e< r b]2
             [a r >e r a r e r<]1 [<b r>f+ r b r f+ r]1 [e r b r >e r< b r]1 [e r b r >e4 r4<]1",
            "@1 o2 l2 e1 e1 e1 e1 c1 c1 e1 e1 a1 a1 b1 b1 e1 e1 b1 e1
             c1 c1 g1 g1 a1 a1 e1 e1 c1 d1 e1 e1 a1 b1 e1 e1",
            "[r2 h16h16h16r16 r4]16 [r4 h8r8 r2]8 [r2 h16h16h16r16 r4]8",
        ],
    },
    Song {
        id: "SONG_HALT",
        tempo: 108,
        parts: [
            "@1 o4 l8 a4. >c <b4 a4 e2. r4 a4. >c e4 d4 c2. r4
             >d4. c <b4 g4 >c4. <b a4 e4 f+4 g4 a4 b4 a2. r4
             r2 e a >c e d2 <b4 g4 >c4. <b a4 f+4 e2. r4
             >e4. d c4 <a4 b4. >c d4 <b4 a4 e4 g+4 b4 a2. r4",
            "@2 o4 l8 [r e r e r a r e]2 [r e r a r >c< r a]2 [r d r g r b r g]1 [r e r a r >c< r a]1
             [r d r f+ r a r f+]1 [r e r a r >c< r a]1
             [r e r a r >c< r a]1 [r d r g r b r g]1 [r d r f+ r a r f+]1 [r e r g r b r g]1
             [r e r a r >c< r a]1 [r d r g r b r g]1 [r e r g+ r b r g+]1 [r e r a r >c< r a]1",
            "@0 o2 l8 [a r a r >e r< a r]4 g r g r >d r< g r a r a r >e r< a r d r d r a r d r a r a r >e r< a r
             a r a r >e r< a r g r g r >d r< g r d r d r a r d r e r e r b r e r
             a r a r >e r< a r g r g r >d r< g r e r e r b r e r a r a r >e r< a r",
            "[k8h16h16 s8h8 k8h16h16 s8h8]16",
        ],
    },
    Song {
        // Three in a bar, for the swing.
        id: "SONG_ORCHARD",
        tempo: 132,
        parts: [
            "@0 o4 l4 dgb >d2< b a2f+ d2. eg b >e2d <b2. a2r
             >c2e d2< b >c<ag b2a g2e f+2a g2. r2.",
            "@2 o4 l4 [rdg]2 [rdf+]2 [reg]2 [rdg]1 [rdf+]1 [reg]1 [rdg]1 [rea]1 [rdg]1 [reg]1 [rdf+]1 [rdg]2",
            "@0 o2 l2. g b a d e >c< g d >c< g a b >c< d g g4>d4<b4",
            "[k4h4h4]16",
        ],
    },
    Song {
        id: "SONG_HILL",
        tempo: 76,
        parts: [
            "@4 o5 l4 r1 g2.e d1 r1 r1 b2.g a1 r1 >c2<b g e2.d c1 r1 <b2>d g f+1 r1 r1
             r1 b2.g e1 r1 r1 >d2.<b a1 r1 >c2<a e a1 g2.e r1 <b2>e g g2.e f+1 r1",
            "@6 o4 l8 [c g >d e<]4 [g >d a b<]4 [<a>e b >c<]4 [d a >e f+<]4
             [c g >d e<]4 [<a>e b >c<]4 [g >d a b<]4 [d a >e f+<]4
             [<b>e g b]4 [c e g >d<]4 [d g b >d<]4 [d f+ a >e<]4
             [e a >c e<]4 [c g >d e<]4 [e b >f+ g<]4 [d a >e f+<]4",
            "@2 o2 l1 c c g g a a d d c c a a g g d d
             e e c c g g d d a a c c e e d d",
            "[w1 r1]16",
        ],
    },
    Song {
        id: "SONG_HOUSE",
        tempo: 76,
        parts: [
            // Four verses, so that a long sit does not wear it out.
            "@5 o4 l4 dgb2 a g f+2 egb>d <c2.r >c<ba>c <b a g2 a f+ d f+ g2.r
             e2bg >c2<ba b2.r a2f+d a>ce2< b2ge g2ec d1
             r2b2 g2.r r2>c2< a2.r r2>d2< b2g2 egaf+ g2.r
             dgb8a8b agf+a8g8 egb>d< >c2.<r >c<ba>c< bagd af+d8e8f+ g1",
            "@3 o4 l2 b g a f+ g b e g a >c< b g f+ a g1
             eg eg dg df+ ce <b>e ce df+
             dg eg ce df+ df+ eg ef+ d1
             b g a f+ g b e g a >c< b g f+ a g1",
            "@0 o2 l2 g>d< d a e b c g a >e< e b d a g1
             eb cg g>d< da a>e< eb cg da
             g>d< eb a>e< da b>f+< eb cd g1
             g>d< d a e b c g a >e< e b d a g1",
            "[r1]32",
        ],
    },
    Song {
        // The accompaniment under the song the player brings home. Channel one
        // is assembled on the cartridge, so its part here is silent.
        id: "SONG_HOME",
        tempo: 92,
        parts: [
            "[r1]26",
            "@3 o4 l2 gb af+ gb eg a>c< af+ f+b gb ge af+ gb g1 @2 l8
             [dgb>d<bgdg]1 [df+a>d<af+df+]1 [egb>e<bgeg]1 [eg>c e c<g e g]1
             [ea>c e c<a e a]1 [df+a>d<af+df+]1 [df+b>d<bf+df+]1 [egb>e<bgeg]1
             [eg>c e c<g e g]1 [df+a>d<af+df+]1 [dgb>d<bgdg]2
             @3 d4g4b4>d4< r1",
            "@3 o2 l4 [g2>d2< f+2>d2< e2b2 c2g2 a2>e2< d2a2 <b2>f+2 e2b2 c2g2 d2a2 g2>d2< g2>d2<]2 g1 r1",
            "[r1]12 [k8h8h8h8 s8h8h8h8]12 [r1]2",
        ],
    },
    Song {
        id: "SONG_SILENCE",
        tempo: 60,
        parts: ["[r1]1", "[r1]1", "[r1]1", "[r1]1"],
    },
];

/// Three tunes for each place. Every one fits the same two bars of harmony, so
/// any choice of six makes a whole song: G D, Em C, Am D, Bm Em, C D, G G.
pub const PHRASES: [&str; 18] = [
    // ferry: bell, stones, moon
    "o4 l4 dgb.a8 f+ad2",
    "o4 l8 grgrbb>dr< ararf+ad4",
    "o4 l4 b2gd a2.r",
    // reeds: lights, frogs, paper boat
    "o4 l8 egbg>e4d4< >c4<g4e2",
    "o4 l8 e4reg4rg c4rce4g4",
    "o4 l4 b.a8gf+ e.f+8g2",
    // halt: train, lamp, mitten
    "o4 l8 aa16a16a>c<aa16a16>ce d4<a4f+4a4",
    "o4 l4 ceae df+a2",
    "o5 l4 ed8c8<ba >d2<a2",
    // orchard: apples, a mitten returned, the swing
    "o5 l8 d<bf+d>d<bf+d egb>e<b4g4",
    "o4 l4 f+b>d<b >e.d8<b2",
    "o4 l4 d.f+8b.f+8 e.g8b.g8",
    // hill: stars, the mill at rest, falling lights
    "o4 l8 ceg>cec<ge df+a>df+4d4",
    "o4 l4 g2.e f+2.a",
    "o5 l8 edc<bagec d4a4>d2",
    // house: the door, the jetty, one more minute
    "o4 l4 ba8g8dg b2g2",
    "o4 l8 gab>dg4d4< b4a4g2",
    "o4 l4 dgb>d g1",
];

const REST: u8 = 72;

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
}

impl Parser<'_> {
    fn number(&mut self) -> Option<u32> {
        let from = self.i;
        while self.i < self.s.len() && self.s[self.i].is_ascii_digit() {
            self.i += 1;
        }
        std::str::from_utf8(&self.s[from..self.i])
            .ok()?
            .parse()
            .ok()
    }
    fn length(&mut self, default: u32) -> Result<u32, String> {
        let mut n = match self.number() {
            Some(d) if d > 0 && (QUARTER * 4).is_multiple_of(d) => QUARTER * 4 / d,
            Some(d) => return Err(format!("length {d} does not divide a bar")),
            None => default,
        };
        let mut add = n / 2;
        while self.s.get(self.i) == Some(&b'.') {
            n += add;
            add /= 2;
            self.i += 1;
        }
        Ok(n)
    }
}

fn expand(text: &str) -> Result<String, String> {
    let Some(close) = text.find(']') else {
        return Ok(text.to_string());
    };
    let open = text[..close].rfind('[').ok_or("] without [")?;
    let tail = &text[close + 1..];
    let digits = tail.bytes().take_while(u8::is_ascii_digit).count();
    let n: usize = tail[..digits].parse().map_err(|_| "repeat count missing")?;
    let body = format!("{} ", &text[open + 1..close]).repeat(n);
    expand(&format!("{}{body}{}", &text[..open], &tail[digits..]))
}

/// Pack one channel. Returns bytes without a terminator, and its length in ticks.
pub fn compile(text: &str, channel: usize) -> Result<(Vec<u8>, u32), String> {
    let text = expand(text)?;
    let mut p = Parser {
        s: text.as_bytes(),
        i: 0,
    };
    let (mut out, mut octave, mut default) = (Vec::new(), 4i32, QUARTER);
    let (mut held, mut total) = (0u32, 0u32);
    while let Some(&c) = p.s.get(p.i) {
        p.i += 1;
        let note = match c {
            b' ' | b'\n' => continue,
            b'o' if channel != 3 => {
                octave = p.number().ok_or("octave")? as i32;
                continue;
            }
            b'>' | b'<' => {
                octave += if c == b'>' { 1 } else { -1 };
                continue;
            }
            b'l' => {
                default = p.length(default)?;
                continue;
            }
            b'@' => {
                out.extend([0xe0, p.number().ok_or("voice")? as u8]);
                continue;
            }
            b'r' => REST,
            b'^' => 73,
            _ if channel == 3 => "kshotw"
                .find(c as char)
                .ok_or(format!("drum {}", c as char))? as u8,
            b'a'..=b'g' => {
                let mut n = [9, 11, 0, 2, 4, 5, 7][(c - b'a') as usize] + (octave - 2) * 12;
                while let Some(&a @ (b'+' | b'-')) = p.s.get(p.i) {
                    n += if a == b'+' { 1 } else { -1 };
                    p.i += 1;
                }
                // The wave channel sounds an octave low for the same number.
                n += if channel == 2 { 12 } else { 0 };
                u8::try_from(n)
                    .ok()
                    .filter(|n| *n < REST)
                    .ok_or("note out of range")?
            }
            _ => return Err(format!("unexpected {}", c as char)),
        };
        let n = p.length(default)?;
        total += n;
        if n != held {
            if !(1..=96).contains(&n) {
                return Err(format!("length of {n} ticks"));
            }
            out.push(0x7f + n as u8);
            held = n;
        }
        out.push(note);
    }
    Ok((out, total))
}

/// Ticks per frame, in 256ths.
pub fn speed(tempo: u32) -> u32 {
    (tempo as f64 * QUARTER as f64 / 60.0 / 59.7275 * 256.0).round() as u32
}

fn bytes(v: &[u8]) -> String {
    v.chunks(24)
        .map(|c| {
            let l: Vec<String> = c.iter().map(|b| b.to_string()).collect();
            format!("    db {}\n", l.join(","))
        })
        .collect()
}

/// Assembly data for the music bank.
pub fn assembly() -> Result<String, String> {
    let (mut table, mut body, mut defs) = (String::new(), String::new(), String::new());
    for (i, s) in SONGS.iter().enumerate() {
        let id = s.id;
        defs += &format!("DEF {id} EQU {i}\n");
        table += &format!(
            "    db {}\n    dw {id}_0, {id}_1, {id}_2, {id}_3\n",
            speed(s.tempo)
        );
        let mut lengths = Vec::new();
        for (c, text) in s.parts.iter().enumerate() {
            let (v, n) = compile(text, c).map_err(|e| format!("{id} channel {}: {e}", c + 1))?;
            lengths.push(n);
            body += &format!("{id}_{c}:\n{}    db $e1\n    dw {id}_{c}\n", bytes(&v));
        }
        if lengths.iter().any(|n| *n != lengths[0]) {
            let bars: Vec<f32> = lengths.iter().map(|n| *n as f32 / 96.0).collect();
            return Err(format!("{id} channels differ in length: {bars:?} bars"));
        }
    }
    let mut phrases = String::from("PhraseTable:\n");
    for (i, text) in PHRASES.iter().enumerate() {
        let (v, n) = compile(text, 0).map_err(|e| format!("phrase {i}: {e}"))?;
        if n != PHRASE {
            return Err(format!("phrase {i} is {n} ticks, not {PHRASE}"));
        }
        phrases += &format!("    dw Phrase_{i}\n");
        body += &format!("Phrase_{i}:\n{}    db $e5\n", bytes(&v));
    }
    // The chord under each eighth of the song, an octave above where it is
    // played. This is what a lifted step sings there.
    let arp = SONGS.iter().find(|s| s.id == "SONG_HOME").unwrap().parts[1];
    let arp = &arp[arp.find("@2").unwrap()..arp.rfind("@3").unwrap()];
    // Past its voice, to the plain notes.
    let (v, n) = compile(&arp[2..], 1)?;
    let steps: Vec<u8> = v.iter().filter(|n| **n < REST).map(|n| n + 12).collect();
    if n != PHRASE * 6 || steps.len() != 96 {
        return Err(format!(
            "{} steps in {n} ticks of the last song",
            steps.len()
        ));
    }
    phrases += &format!("HomeSteps:\n{}", bytes(&steps));
    let mut freq = String::from("NoteTable:\n");
    for n in 0..REST as i32 {
        let f = 440.0 * 2f64.powf((n - 33) as f64 / 12.0);
        freq += &format!("    dw {}\n", (2048.0 - 131072.0 / f).round() as i32);
    }
    Ok(format!(
        "{defs}SECTION \"Score\", ROMX, BANK[3]\nSongTable:\n{table}{phrases}{freq}{body}"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn score_is_in_time() {
        assembly().unwrap();
        // Known bad: a phrase with a missing beat, a wrong length, an unknown drum.
        assert_ne!(compile("o4 l4 dgb f+ad2", 0).unwrap().1, PHRASE);
        assert!(compile("c5", 0).is_err());
        assert!(compile("x4", 3).is_err());
        assert!(compile("o9 c4", 0).is_err());
    }
}
