//! Is what the neighbours say true?
//!
//! Every line in the story is listed here. A line that speaks of the past, of
//! the player's habits or of tonight's weather has a condition. The conditions
//! are judged on a diary, kept by watching the screen, the walker and the
//! buttons, and never on the rule that chose the line. A line that is in
//! neither list fails too, so a new one cannot be added without a decision.
use super::{player::Symbols, sprites};
use crate::libretro::{Console, pad};
use std::collections::{BTreeMap, BTreeSet};

/// The story as it is written. What the lines say and how the flags count is
/// read from here. What they mean is not.
pub const STORY: &str = include_str!("../../asm/home/story.asm");

const SECOND: u32 = 60;
/// The seat of each place, none in the orchard.
pub const SEATS: [Option<u16>; 6] = [Some(648), Some(256), Some(256), None, Some(804), Some(200)];

/// One evening, as somebody looking over the player's shoulder would note it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Night {
    /// Postcards found, a bit each.
    pub cards: u32,
    /// Tune kept in each place, 1 to 3.
    pub kept: [u8; 6],
    /// Frames spent sitting, sitting in the seat itself, and hurrying.
    pub sat: [u32; 6],
    pub seat: [u32; 6],
    pub ran: [u32; 6],
    pub turned: [bool; 6],
    /// Stretches of 64 pixels walked with Up held.
    pub lifts: [u16; 6],
    /// Who was talked to.
    pub met: BTreeSet<String>,
    /// How often the choir was answered rightly.
    pub choir: u32,
    pub mitten: bool,
    pub returned: bool,
    pub lever: bool,
    pub boat: bool,
    pub kite: bool,
    pub hushed: bool,
    pub slept: bool,
    pub door: bool,
    /// Took the lane, where the orchard comes before the halt.
    pub lane: bool,
    /// 1 joined while sitting, 2 caught up, 3 was there from the start.
    pub wick: u8,
    pub ignored: u32,
    pub followed: u32,
    pub frames: u32,
}

impl Night {
    fn card(&self, n: u32) -> bool {
        self.cards >> n & 1 == 1
    }
    fn found(&self, place: usize) -> u32 {
        (self.cards >> (place * 3) & 7).count_ones()
    }
    fn lifted(&self) -> u32 {
        self.lifts.iter().map(|l| l.count_ones()).sum()
    }
    fn met(&self, who: &str) -> bool {
        self.met.contains(who)
    }
    /// Bring the same tunes as on another evening, and have done what it takes.
    pub fn repeat(&mut self, other: &Night, to: usize) {
        for (p, k) in other.kept.into_iter().enumerate().take(to) {
            // A mitten cannot be given back twice in one breath. Leave it.
            if k > 0 && (p, k) != (3, 2) {
                self.cards |= 1 << (p as u32 * 3 + k as u32 - 1);
                self.kept[p] = k;
            }
        }
        self.boat = self.card(5);
        self.lever = self.card(7);
        self.hushed = self.card(13);
        self.mitten = self.card(8) && !self.returned;
        if self.card(4) {
            self.met.insert("Ollo".into());
        }
        for (p, c) in [(0, 2), (1, 3), (2, 8), (4, 14), (5, 17)] {
            if self.card(c) {
                self.sat[p] = self.sat[p].max(4 * SECOND);
                self.seat[p] = self.seat[p].max(4 * SECOND);
            }
        }
    }
}

/// What is true at the moment a line is on the screen.
pub struct Now<'a> {
    pub past: &'a [Night],
    pub tonight: &'a Night,
    pub place: usize,
    pub in_seat: bool,
    pub since_run: u32,
    pub since_star: u32,
    pub since_rain: u32,
    pub kite_up: bool,
}

impl Now<'_> {
    fn last(&self, f: impl Fn(&Night) -> bool) -> bool {
        self.past.last().is_some_and(f)
    }
    fn ever(&self, f: impl Fn(&Night) -> bool) -> bool {
        self.past.iter().any(f)
    }
    /// 0 on the first evening, then five kinds in turn.
    fn night(&self) -> usize {
        match self.past.len() {
            0 => 0,
            n => (n - 1) % 5 + 1,
        }
    }
    fn same_tune(&self, place: usize) -> bool {
        let k = self.tonight.kept[place];
        self.place == place && k > 0 && self.last(|n| n.kept[place] == k)
    }
    fn other_tune(&self, place: usize) -> bool {
        let k = self.tonight.kept[place];
        self.place == place && k > 0 && self.last(|n| n.kept[place] > 0 && n.kept[place] != k)
    }
    fn every_night(&self, f: impl Fn(&Night) -> bool) -> bool {
        self.past.iter().all(f)
    }
    fn knows_bram(&self) -> bool {
        self.tonight.met("Bram") || self.ever(|n| n.met("Bram"))
    }
}

type Holds = fn(&Now) -> bool;
type Claim = (&'static str, Holds);

/// Lines that are only sometimes true, and when.
#[rustfmt::skip]
pub const CLAIMS: &[Claim] = &[
    // Nan's letters
    ("I still have the quiet you brought me last time.", |n| n.last(|l| l.kept == [0; 6])),
    ("I have hummed your last one all week.", |n| n.last(|l| l.kept != [0; 6])),
    ("It looks like rain. You do not melt. I checked.", |n| n.night() == 1),
    ("Where you sang high last time, the path hums it.", |n| n.last(|l| l.lifted() > 0)),
    ("Too warm to sleep. The small lights think so too.", |n| n.night() == 2),
    ("The wind took my washing. See a sock? Be kind.", |n| n.night() == 3),
    ("It will be in your face all the way. Lean on it a bit.", |n| n.night() == 3),
    ("Snow today. I put the big kettle on. And the small one.", |n| n.night() == 4),
    ("Sit somewhere on the way. Snow is best heard so.", |n| n.night() == 4),
    ("They say the stars will fall tonight. Mind your shell.", |n| n.night() == 5),
    // Pell
    ("Rain on the water. Only the lake going visiting.", |n| n.night() == 1 && n.since_rain < 120),
    ("Warm one. Look at them all, out over the planks.", |n| n.night() == 2),
    ("Leaves everywhere. I swept. I have stopped sweeping.", |n| n.night() == 3),
    ("Snow! I scraped the boat. It was still cold.", |n| n.night() == 4),
    ("Look up now and then tonight. One fell in my tea.", |n| n.night() == 5),
    ("You came back. The hummers mostly do.", |n| !n.past.is_empty()),
    ("You went by rather fast last time. My bell missed you.", |n| n.last(|l| l.ran[0] >= 2 * SECOND && !l.card(0))),
    ("My bell ringer! They still talk of it over there.", |n| n.last(|l| l.card(0))),
    ("I counted your skips last time. I won't say.", |n| n.last(|l| l.card(1))),
    ("You sat with the moon last time. It asked after you.", |n| n.last(|l| l.card(2) && l.seat[0] > 0)),
    ("Across the water, someone is getting tired of this.", |n| n.tonight.card(0)),
    // how Wick joins
    ("Oh! You stopped. Hardly anyone stops.", |n| n.past.is_empty() && n.in_seat),
    ("Wait! I am not built for running. I have no legs.", |n| n.past.is_empty() && n.tonight.wick == 0),
    ("I'm Wick. You went right past me. I came anyway.", |n| n.place == 1 && !n.tonight.card(3)),
    // Ollo
    ("You again! Still one voice short. Still yours.", |n| n.ever(|l| l.met("Ollo")) && !n.ever(|l| l.card(4))),
    ("Our turtle! We kept your place by the log.", |n| n.ever(|l| l.card(4))),
    ("Shh. We had it all day, and now it is gone. Help us.", |n| n.ever(|l| l.card(4))),
    ("You came. Now we can stop humming and sing.", |n| n.ever(|l| l.card(4))),
    ("From the top then. Left, Up, Right. Low to high.", |n| n.tonight.met("Ollo")),
    ("That was it! You can hear the gap close, can't you?", |n| n.tonight.choir == 0 && !n.ever(|l| l.card(4))),
    ("There it is again. We only ever lose it between walks.", |n| n.ever(|l| l.card(4))),
    ("Better every time. Don't tell the others I said so.", |n| n.tonight.choir > 0),
    ("Only the boat now, going nowhere very peacefully.", |n| n.tonight.boat),
    // Moss
    ("I am going to the ferry. I left this morning. Or May.", |n| n.place != 0),
    ("You live here? How quick. I am nearly past the garden.", |n| n.place == 5),
    ("You again! We are both fast. It is downhill now.", |n| n.place == 4 && n.ever(|l| l.met("Moss"))),
    ("An apple fell next to me. I am three days into it.", |n| n.place == 3),
    ("I considered the train. But then you miss it all.", |n| n.place == 2),
    ("I can smell the lake. Or I am the lake. Damp, so.", |n| n.place == 1),
    ("Made it! You took six walks. I took one.", |n| n.place == 0 && n.past.len() == 6),
    ("The boat goes at first light. I may run for it.", |n| n.place == 0),
    // boat and kite
    ("Your boat from last time. It has been here since.", |n| n.last(|l| l.boat) && !n.tonight.boat),
    ("The paper boat. It knew the way, and it got in first.", |n| n.tonight.boat),
    ("Your kite, still up from last time. It tugs hello.", |n| n.last(|l| l.kite) && n.kite_up),
    ("The string hums in your hand. All well up there.", |n| n.kite_up),
    // the bench
    ("Something soft. A mitten. A left one.", |n| n.tonight.met("Bram")),
    ("You know it before you look. Small, red, and lost.", |n| n.ever(|l| l.card(8))),
    ("The red mitten, back on its bench. It likes it here.", |n| n.ever(|l| l.card(8))),
    ("Something soft. You don't need to look this time.", |n| n.ever(|l| l.card(8))),
    // Tamsin and the lever
    ("Want a go? There's the lever. Wait for the third one.", |n| !n.tonight.lever),
    ("Evening. So that was you, then! Clean as a bell.", |n| n.tonight.lever && !n.ever(|l| l.met("Tamsin"))),
    ("I keep the signals by ear. You pulled it on the third.", |n| n.tonight.lever),
    ("You came back. The trains never do. Same ones, I mean.", |n| n.ever(|l| l.met("Tamsin"))),
    ("I knew that pull. Nobody else waits for the third.", |n| n.tonight.lever && n.ever(|l| l.met("Tamsin"))),
    ("My relief is here! Lever's where you left it.", |n| n.last(|l| l.lever) && !n.tonight.lever),
    ("The driver blew for you? All I get is the draught.", |n| n.tonight.card(6)),
    ("NEXT TRAIN whenever somebody pulls the lever.", |n| n.tonight.lever),
    ("It says clear. You pull it again, for the sound.", |n| n.tonight.lever),
    ("One leaf. The tree would like a rest.", |n| n.tonight.card(9)),
    // Quill's notes
    ("A note: HAVE WE MET THIS STAR BEFORE? LATE. Q.", |n| n.night() == 1),
    ("A note: DO NOT FEED THE OWL. THE OWL SAID SO. Q.", |n| n.night() == 2),
    ("A note: CHART 9 BLEW AWAY. IT WAS WRONG ANYWAY. Q.", |n| n.night() == 3),
    ("A note: FOUND A NEW STAR. NO. IT WAS SNOW. Q.", |n| n.night() == 4),
    ("A note: DON'T WAIT UP. I SHALL BE COUNTING. Q.", |n| n.night() == 5),
    // Bram
    ("Have you seen a mitten? Like this one. But left.", |n| !n.ever(|l| l.met("Bram"))),
    ("I had it here. I had it on the bench.", |n| n.place == 2),
    ("I had it at the station. I had it on the bench.", |n| n.place != 2),
    ("I lost a mitten again. Gran says it's on purpose.", |n| n.ever(|l| l.returned)),
    ("Don't laugh. It's gone again. The bench, I think.", |n| n.last(|l| l.returned)),
    ("Still looking. It is small and red and left. Like me.", |n| n.ever(|l| l.met("Bram")) && !n.ever(|l| l.returned)),
    ("I looked all round it. I didn't look on it.", |n| n.place == 2 && !n.tonight.mitten),
    ("There's a swing. Go on. Press A at the bottom.", |n| n.place == 3),
    ("It's fine. I have one warm hand and one pocket.", |n| !n.tonight.returned),
    ("That's it! That's the one! It's still warm!", |n| n.tonight.mitten),
    ("I kept this one on so it would know what to match.", |n| n.tonight.mitten),
    ("Look. Two.", |n| n.tonight.returned),
    // Quill
    ("Ah, a second pair of eyes. I've lost a figure again.", |n| n.ever(|l| l.met("Quill"))),
    ("You again, good. I have looked at it too long myself.", |n| n.ever(|l| l.met("Quill"))),
    ("My best assistant! Mine is the only sky that wanders.", |n| n.last(|l| l.card(12))),
    ("There you are. I kept the telescope warm for you.", |n| n.last(|l| l.card(12))),
    ("So THAT is where it goes. I'll draw a little arrow.", |n| n.tonight.card(12)),
    ("Still. Stiller than a picture of it.", |n| n.tonight.hushed),
    // Nan at the door
    ("You are wet right through. Good. The kettle is on.", |n| n.night() == 1),
    ("You are wet, and you sat down in it. Of course.", |n| n.night() == 1 && n.tonight.sat != [0; 6]),
    ("The door was open anyway. It is that warm. Hello, you.", |n| n.night() == 2),
    ("Quick, before the leaves get in. Too late. Hello.", |n| n.night() == 3),
    ("Stamp your feet. I saw you come down the bank.", |n| n.night() == 4),
    ("Did you wish? No, don't say. Tell the kettle.", |n| n.night() == 5),
    ("I have kept our places at the end. Bring the song.", |n| !n.past.is_empty()),
    ("I have been saving my ears all day. Come to the water.", |n| !n.past.is_empty()),
    ("You walk past your own front door, to where the lake is.", |n| !n.tonight.door),
    ("There you are. I had the door open and everything.", |n| !n.tonight.door),
    // Nan at the end
    ("Six places and not one gap. I counted on my fingers.", |n| n.tonight.kept.iter().all(|k| *k > 0)),
    ("The same as last time, note for note. Good.", |n| n.last(|l| l.kept == n.tonight.kept) && n.tonight.kept != [0; 6]),
    ("I like the quiet parts. That's you looking at things.", |n| n.tonight.kept.contains(&0) && n.tonight.kept != [0; 6]),
    ("Not one note. What a long, lovely quiet. Thank you.", |n| n.tonight.kept == [0; 6]),
    ("And your own feet, high and clear all the way through.", |n| n.tonight.lifted() >= 72),
    ("And your own feet, singing high in places. I heard.", |n| n.tonight.lifted() > 0),
    ("And you brought a light with you. Come in, both.", |n| n.tonight.wick > 0),
    ("Your song is in the book. Good night.", |n| n.tonight.kept != [0; 6]),
    ("One quiet page in the book. Good night.", |n| n.tonight.kept == [0; 6]),
    // Wick
    ("The bench again. It is ours now.", |n| n.place == 0 && n.in_seat && n.last(|l| l.seat[0] > 0)),
    ("This is where I found you sitting.", |n| n.place == 1 && n.in_seat && n.past.first().is_some_and(|l| l.wick == 1)),
    ("Same blanket. Same sky. Nearly.", |n| n.place == 4 && n.in_seat && n.last(|l| l.seat[4] > 0)),
    ("You never sat down here last time.", |n| n.last(|l| l.sat[n.place] < SECOND)),
    ("You sat down. That is how I knew.", |n| n.tonight.wick == 1),
    ("I still live here, on paper.", |n| n.place == 1 && n.ever(|l| l.card(3)) || n.tonight.card(3)),
    ("You don't stop much, do you?", |n| n.tonight.sat.iter().all(|t| *t < SECOND) && n.tonight.cards.count_ones() <= 1),
    ("You always bring this one from here", |n| n.past.len() > 2 && n.tonight.kept[n.place] > 0 && n.every_night(|l| l.kept[n.place] == n.tonight.kept[n.place])),
    ("That tune again! I hoped so.", |n| n.same_tune(0)),
    ("You changed it. I like both.", |n| n.other_tune(0)),
    ("The same reeds, the same tune.", |n| n.same_tune(1)),
    ("You chose another one here before.", |n| n.other_tune(1)),
    ("Our old halt tune. It still fits.", |n| n.same_tune(2)),
    ("Not the one you kept last time.", |n| n.other_tune(2)),
    ("Orchard song, same as last time. Good", |n| n.same_tune(3)),
    ("You swapped the orchard tune.", |n| n.other_tune(3)),
    ("That hill tune again! It's yours.", |n| n.same_tune(4)),
    ("Another hill tune. Same hill, though.", |n| n.other_tune(4)),
    ("All three cards! I looked too.", |n| n.tonight.found(n.place) == 3),
    ("A mitten, small and red. Whose?", |n| n.tonight.mitten && !n.knows_bram()),
    ("Bram's mitten. I know that red.", |n| n.tonight.mitten && n.knows_bram()),
    ("Bram had two warm hands. Your doing.", |n| n.tonight.returned),
    ("I think your boat beat us home.", |n| n.tonight.boat && n.place == 5),
    ("You ran here last time. This is nice", |n| n.last(|l| l.ran[n.place] >= 4 * SECOND) && n.tonight.ran[n.place] < 4 * SECOND),
    ("We are going very fast. I am small.", |n| n.since_run < 2 * SECOND && n.tonight.ran[n.place] >= 5 * SECOND),
    ("You went back for a look. I like it.", |n| n.tonight.turned[n.place]),
    ("You find your own way. I'll follow.", |n| n.tonight.ignored >= 2),
    ("I won't point. You like to find it.", |n| n.past.iter().chain([n.tonight]).map(|l| l.ignored as i32 - l.followed as i32).sum::<i32>() >= 3),
    ("No card from the halt. Look again?", |n| n.place == 2 && n.tonight.found(2) == 0),
    ("All that sky, and no card of it yet.", |n| n.place == 4 && n.tonight.found(4) == 0),
    ("No tune from here last time. Listen?", |n| n.last(|l| l.kept[n.place] == 0)),
    ("I know all your footsteps now.", |n| n.past.len() >= 5),
    ("Slowly tonight? Or the fast way?", |n| n.place == 0 && n.tonight.ran[0] < 2 * SECOND && (n.ever(|l| l.ran.iter().any(|r| *r >= 8 * SECOND)) || n.tonight.ran.iter().any(|r| *r >= 8 * SECOND))),
    ("We could sit down. You like sitting.", |n| n.ever(|l| l.sat.iter().any(|r| *r >= 7 * SECOND)) || n.tonight.sat.iter().any(|r| *r >= 7 * SECOND)),
    ("You came back! I was looking out.", |n| n.ever(|l| l.wick > 0)),
    ("There's the lamp. I'll be quiet now.", |n| n.place == 5),
    ("Rain! Each drop is a very short song.", |n| n.since_rain < 2 * SECOND),
    ("Cousins of mine. They say little.", |n| n.night() == 2),
    ("Hold on to me. No, I'll hold you.", |n| n.night() == 3),
    ("I melt the snow a little. Sorry.", |n| n.night() == 4),
    ("One fell! Did you see it? I did.", |n| n.since_star < 7 * SECOND),
    ("You told the mill to hush. It did!", |n| n.tonight.hushed),
    ("We can turn round, you know. Any time", |n| n.place > 0),
    ("You dozed off. I kept the light on.", |n| n.tonight.slept),
    // the six keepsakes, as they are handed over
    ("Company", |n| n.tonight.wick > 0),
    ("Every corner", |n| (0..5).any(|p| n.tonight.found(p) == 3)),
    ("Five good seats", |n| SEATS.iter().zip(n.tonight.seat).all(|(s, t)| s.is_none() || t >= 2 * SECOND)),
    ("The same song", |n| n.last(|l| l.kept == n.tonight.kept)),
    ("Running late", |n| n.tonight.frames < 200 * SECOND && n.tonight.ran.iter().sum::<u32>() > 10 * SECOND),
    ("A whole song", |n| n.tonight.kept.iter().all(|k| *k > 0)),
];

/// Lines that are true whenever they can be said: what somebody is like, what
/// can be seen at that moment, or what the buttons do.
pub const PLAIN: &[&str] = &[
    "The lake house is warm. The kettle is on.",
    "Take the long way. Every way home has a song in it.",
    "Keep one tune from each place, and bring me yours.",
    "Hold Up as you go and your steps sing it higher.",
    "Bring me whatever the evening gives you. No hurry.",
    "I have saved you the window seat and some cake.",
    "You are part way home already. Start a new walk?",
    "Your old walks got wet and cannot be read. I am sorry.",
    "This is a fresh start. The rest is as it was.",
    "This cartridge did not keep the walk. Check its battery.",
    "No songs yet. Walk home once and one will be here.",
    "Last boat's in. Walking home? Hold B if you must run.",
    "If something lets you, press A. Down sits you down.",
    "Your steps sing. Hold Up to lift them. Off you go.",
    "A bell, a bucket of stones, a bench at the end.",
    "That's the whole tour. Mind the swans.",
    "There aren't any swans. I like to mention them.",
    "It swings a while after you let go.",
    "Across the water, another bell answers.",
    "A bucket of flat stones. HELP YOURSELF, it says.",
    "Hold A to lean back. Let go to throw.",
    "It skips away into the dark, and the rings come back.",
    "Plop. The lake has one more stone.",
    "A fish jumped, and for a moment there were two moons.",
    "You sit. The reeds decide that you are one of them.",
    "I'm Wick. Very small, but I go a long way.",
    "May I come? Select tells me to hush.",
    "Select tells me to hush, if you like.",
    "Shh. We are one voice short, and the moon is up.",
    "Left is low. Up is middle. Right is high. Watch us.",
    "We sing, then you sing it back. Yes?",
    "Left low, then Up, Right high. Watch.",
    "Hm. Brave, though.",
    "An old boat. On the seat a page of somebody's letter.",
    "You fold it twice, and twice again.",
    "It sits up and sails. It knows where to go.",
    "You leave it. Some letters are only resting.",
    "One post, two arms. STATION ROAD and ORCHARD LANE.",
    "By the station, then. The orchard will keep.",
    "By the orchard, then. Trains run late anyway.",
    "You go the other way? How quick. Mind my trail.",
    "Don't let me keep you. I am passing a leaf.",
    "Something soft is under you. A mitten.",
    "Small. Red, you think. It smells of apples.",
    "NEXT TRAIN through, not stopping.",
    "NEXT TRAIN when the signal says so.",
    "You wave at every window. In the end one, a hand.",
    "Evening. I keep the signals. I can't see, mind.",
    "I go by the bell. One, two, and pull on the third.",
    "When one goes by, wave. Press A. They like that.",
    "I had a cousin who was a tunnel inspector. Proud.",
    "A signal lever. Listen for three bells, then A.",
    "Down the line a lamp turns over. All clear.",
    "On the third! Everyone is early at first.",
    "That was the third going by. A little sooner.",
    "The last apples hold on. Press A to lean on it.",
    "You keep the small one. Small ones are always best.",
    "A note: GONE UP THE HILL. SUPPER IS IN THE OVEN. Q.",
    "You put the note back just as it was.",
    "A plank, two ropes, and a kind old branch.",
    "Press A each time you pass the bottom.",
    "For a moment you can see the whole way home.",
    "You sway to a stop. That was nice too.",
    "A paper kite, tied to its post. Its tail is asleep.",
    "It climbs to the end of its string, and looks about.",
    "It will still be up there when you come by again.",
    "Careful of the charts. Well, no, they're wrong.",
    "I lose a figure every night. Look, and A asks me.",
    "There's a blanket further on, if you like them falling.",
    "The miller stops at nine. You can hear it stop.",
    "You step back. The sky goes on being up there.",
    "You lie back. Keep count of them if you like.",
    "Exactly so. Quill got a different number.",
    "Or was it? They were quick.",
    "A wall the right height to lean on. Hold A and hush.",
    "The sails stop, and stay stopped. The grass thinks.",
    "The mill creaks on. Hold A until it forgets you.",
    "You can see the lamp from here. It will keep.",
    "Two cups on the table. One is yours.",
    "I heard you on the path. Nobody else walks like that.",
    "Now then. Did you bring me one? Come to the water.",
    "I have blanket and cup. You bring the song. Come on.",
    "Go on to the end. Songs carry best on the jetty.",
    "Sit. Let's hear it, then. All of it, ferry first.",
    "Kettle's on. Come in and tell me the rest.",
    "I will remember it for you. Good night.",
];

/// Every line of the story, its rows joined by spaces.
pub fn lines(source: &str) -> Vec<String> {
    source
        .lines()
        .filter_map(|l| {
            let t = l.trim();
            let rest = t
                .strip_prefix("say ")
                .or_else(|| t.strip_prefix("Line")?.split_once(": line ").map(|p| p.1))?;
            Some(
                rest.split('"')
                    .skip(1)
                    .step_by(2)
                    .collect::<Vec<_>>()
                    .join(" "),
            )
        })
        .collect()
}

/// A number the story file defines.
pub fn number(name: &str) -> u8 {
    let d = format!("DEF {name} EQU ");
    let l = STORY.lines().find_map(|l| l.strip_prefix(&d));
    let l = l.unwrap_or_else(|| panic!("no {name}"));
    l.split_whitespace().next().unwrap().parse().unwrap()
}

/// Lines that are in no list, or in two.
pub fn unlisted(source: &str) -> Vec<String> {
    let claimed = |l: &str| CLAIMS.iter().filter(|c| c.0 == l).count();
    let plain = |l: &str| PLAIN.iter().filter(|p| **p == l).count();
    lines(source)
        .into_iter()
        .filter(|l| claimed(l) + plain(l) != 1)
        .collect()
}

/// Watches a walk and writes down what happens, then checks what is said.
pub struct Diary {
    pub past: Vec<Night>,
    pub tonight: Night,
    known: BTreeMap<String, Option<Holds>>,
    /// Every line seen, and how often.
    pub heard: BTreeMap<String, u32>,
    /// Lines that were not true when they were shown.
    pub wrong: Vec<String>,
    showing: String,
    name: String,
    place: usize,
    far: u16,
    still: u32,
    since_run: u32,
    since_star: u32,
    since_rain: u32,
    kite_up: bool,
    in_seat: bool,
    since_seat: u32,
    lead: Option<(u8, u8)>,
    card: u8,
    finale: bool,
    star: u8,
    drop: u8,
}

impl Diary {
    pub fn new(past: Vec<Night>, tonight: Night) -> Self {
        let sheet = sprites::sheet();
        let tile = |n: &str| sheet.defs.iter().find(|d| d.0 == n).unwrap().1 as u8;
        let mut known: BTreeMap<String, Option<Holds>> =
            PLAIN.iter().map(|p| (p.to_string(), None)).collect();
        known.extend(CLAIMS.iter().map(|c| (c.0.to_string(), Some(c.1))));
        // A line nobody has judged counts as false.
        for l in unlisted(STORY) {
            known.insert(l, Some(|_| false));
        }
        Self {
            past,
            tonight,
            known,
            heard: BTreeMap::new(),
            wrong: vec![],
            showing: String::new(),
            name: String::new(),
            place: 6,
            far: 0,
            still: 0,
            since_run: 9999,
            since_star: 9999,
            since_rain: 9999,
            kite_up: false,
            in_seat: false,
            since_seat: SECOND,
            lead: None,
            card: 0,
            finale: false,
            star: tile("SPR_METEOR"),
            drop: tile("SPR_DROP"),
        }
    }

    /// After every frame.
    pub fn look(&mut self, c: &Console, s: &Symbols, buttons: u16) {
        let w = c.work();
        let byte = |n: &str| w[s.at(n) - 0xc000];
        let word = |n: &str| {
            let i = s.at(n) - 0xc000;
            u16::from_le_bytes([w[i], w[i + 1]])
        };
        let (place, x) = (byte("wScene") as usize, word("wX"));
        let flat = byte("wFlat") == 1;
        let native = word("wNative") as usize;
        if place > 5 {
            if std::mem::take(&mut self.finale) {
                let n = std::mem::take(&mut self.tonight);
                self.past.push(n);
                self.tonight.wick = 3;
            }
        } else if !flat {
            self.walked(place, x, byte("wPose"), buttons, byte("wFrozen") == 1);
            let t = &mut self.tonight;
            let at = s.at("wKept") - 0xc000;
            t.kept.copy_from_slice(&w[at..at + 6]);
            // A lead counts down. One with more time than the last is a new one.
            let lead = (byte("wWickTool") == 2).then(|| (byte("wWickArg"), byte("wWickClock")));
            if let Some((l, left)) = self.lead
                && lead.is_none_or(|n| n.0 != l || n.1 > left)
            {
                if byte("wPrompt") == l + 1 {
                    t.followed += 1;
                } else {
                    t.ignored += 1;
                }
            }
            self.lead = lead;
        } else if byte("wFade") == 0 && native == 0 && byte("wCardNow") < 18 {
            // A postcard fills the screen.
            self.tonight.cards |= 1 << byte("wCardNow");
        }
        for n in [
            &mut self.since_run,
            &mut self.since_star,
            &mut self.since_rain,
        ] {
            *n += 1;
        }
        if let Some(o) = c.peek(0xfe00, 160) {
            for o in o.chunks(4).filter(|o| (1..160).contains(&o[0])) {
                if o[2] == self.star {
                    self.since_star = 0;
                }
                if o[2] == self.drop {
                    self.since_rain = 0;
                }
            }
        }
        if native == s.at("FinaleWords") {
            self.finale = true;
            let card = byte("wCardNow");
            if flat && byte("wFade") == 0 && card >= 18 && card != self.card {
                self.card = card;
                let title = card_title(card);
                self.say(&title);
            }
        }
        self.read(c, byte("wPaperY"));
    }

    fn walked(&mut self, place: usize, x: u16, pose: u8, buttons: u16, frozen: bool) {
        if place != self.place {
            (self.place, self.far) = (place, x);
        }
        self.in_seat = pose == 3 && SEATS[place].is_some_and(|s| s.abs_diff(x) < 29);
        // Words take a moment to appear. Somebody may get up meanwhile.
        self.since_seat = if self.in_seat { 0 } else { self.since_seat + 1 };
        let t = &mut self.tonight;
        t.frames += !frozen as u32;
        t.turned[place] |= self.far >= x + 96;
        self.far = self.far.max(x);
        match pose {
            1 | 2 if buttons & pad::UP != 0 => t.lifts[place] |= 1 << (x / 64).min(15),
            3 => {
                t.sat[place] += 1;
                t.seat[place] += self.in_seat as u32;
            }
            _ => {}
        }
        if pose == 2 && !frozen {
            t.ran[place] += 1;
            self.since_run = 0;
        }
        self.still = if buttons == 0 && !frozen {
            self.still + 1
        } else {
            0
        };
        t.slept |= self.still > 38 * SECOND;
    }

    /// The words on the paper, once they are all there.
    fn read(&mut self, c: &Console, paper: u8) {
        if paper > 120 {
            self.showing.clear();
            self.name.clear();
            return;
        }
        let Some(map) = c.peek(0x9c00, 128) else {
            return;
        };
        let row = |r: usize| -> String {
            map[r * 32 + 1..r * 32 + 20]
                .iter()
                .map(|&t| {
                    if (128..220).contains(&t) {
                        (t - 96) as char
                    } else {
                        '\n'
                    }
                })
                .collect()
        };
        self.name = row(0).split('\n').next().unwrap().trim().to_string();
        let rows: Vec<String> = (1..4).map(|r| row(r).replace('\n', " ")).collect();
        let text = rows
            .iter()
            .map(|r| r.trim())
            .filter(|r| !r.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        if text != self.showing && self.known.contains_key(&text) {
            self.say(&text);
            self.happened(&text);
            self.showing = text;
        }
    }

    fn say(&mut self, text: &str) {
        *self.heard.entry(text.to_string()).or_default() += 1;
        let now = Now {
            past: &self.past,
            tonight: &self.tonight,
            place: self.place,
            in_seat: self.since_seat < SECOND,
            since_run: self.since_run,
            since_star: self.since_star,
            since_rain: self.since_rain,
            kite_up: self.kite_up || self.past.last().is_some_and(|n| n.kite),
        };
        if let Some(Some(holds)) = self.known.get(text)
            && !holds(&now)
        {
            self.wrong.push(format!(
                "\"{text}\" in place {} on walk {}, {} ignored, {} followed, {:?} {:b}",
                self.place,
                self.past.len() + 1,
                self.tonight.ignored,
                self.tonight.followed,
                self.tonight.sat,
                self.tonight.cards
            ));
        }
    }

    /// Some lines are also the news of something done.
    fn happened(&mut self, text: &str) {
        let t = &mut self.tonight;
        if !self.name.is_empty() {
            t.met.insert(self.name.clone());
        }
        let is = |l: &[&str]| l.iter().any(|s| text.starts_with(s));
        if is(&["Oh! You stopped."]) {
            t.wick = 1;
        } else if is(&["Wait! I am not"]) {
            t.wick = 2;
        } else if is(&[
            "That was it! You",
            "There it is again.",
            "Better every time.",
        ]) {
            t.choir += 1;
        } else if is(&["Something soft", "You know it before", "The red mitten,"]) {
            t.mitten = true;
        } else if is(&["I kept this one on"]) {
            (t.mitten, t.returned) = (false, true);
        } else if is(&["Down the line a"]) {
            t.lever = true;
        } else if is(&["You fold it twice,"]) {
            t.boat = true;
        } else if is(&["It climbs to the"]) {
            t.kite = true;
            self.kite_up = true;
        } else if is(&["Your kite, still"]) {
            t.kite = true;
        } else if is(&["The sails stop,"]) {
            t.hushed = true;
        }
        t.door |= self.name == "Nan" && self.place == 5;
    }
}

/// First row of a postcard's words.
fn card_title(card: u8) -> String {
    let d = format!("Words{card}: words \"");
    let l = STORY.lines().find_map(|l| l.strip_prefix(&d)).unwrap();
    l.split('"').next().unwrap().to_string()
}

// ---- evenings nobody played -------------------------------------------------

/// A small repeatable source of chance.
pub struct Dice(pub u64);

impl Dice {
    pub fn roll(&mut self, n: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 16) % n as u64) as u32
    }
    pub fn one_in(&mut self, n: u32) -> bool {
        self.roll(n) == 0
    }
}

/// An evening that could have happened, as far as place `to`.
pub fn made_up(dice: &mut Dice, to: usize, walk: usize) -> Night {
    let mut n = Night::default();
    // Some walkers see everything, some nothing.
    let keen = dice.roll(4);
    let fast = dice.roll(4);
    let high = dice.roll(4);
    for p in 0..to {
        for k in 0..3 {
            if dice.roll(4) < keen + 1 {
                n.cards |= 1 << (p * 3 + k);
            }
        }
        n.sat[p] = if dice.one_in(2) {
            0
        } else {
            dice.roll(14) * SECOND
        };
        n.ran[p] = dice.roll(4).min(fast) * dice.roll(5) * SECOND;
        n.turned[p] = dice.one_in(4);
        n.lifts[p] = match high {
            0 => 0,
            1 => 1 << dice.roll(16),
            2 => dice.roll(65536) as u16,
            _ => 0xffff,
        };
    }
    let met = |n: &mut Night, who: &str| {
        n.met.insert(who.to_string());
    };
    for (p, who) in [
        (0, "Pell"),
        (1, "Ollo"),
        (2, "Tamsin"),
        (3, "Bram"),
        (4, "Quill"),
    ] {
        if p < to && dice.roll(4) <= keen {
            met(&mut n, who);
        }
    }
    if (1..7).contains(&walk) && 6 - walk < to && dice.one_in(2) {
        met(&mut n, "Moss");
    }
    // What was found says what was done.
    if n.card(4) {
        met(&mut n, "Ollo");
        n.choir = 1;
    }
    n.boat = n.card(5);
    n.lever = n.card(7);
    n.mitten = n.card(8);
    if !n.mitten || to < 4 {
        n.cards &= !(1 << 10);
    }
    if n.card(10) {
        met(&mut n, "Bram");
        (n.mitten, n.returned) = (false, true);
    }
    n.kite = to > 4 && dice.one_in(2);
    n.hushed = n.card(13);
    for (p, card) in [(0, 2), (1, 3), (2, 8), (4, 14), (5, 17)] {
        if n.card(card) || n.sat[p] > 0 && dice.one_in(2) {
            n.sat[p] = n.sat[p].max(4 * SECOND);
            n.seat[p] = n.sat[p];
        }
    }
    for p in 0..to {
        // A tune is only kept where its card was found.
        let have: Vec<u8> = (0..3)
            .filter(|k| n.card(p as u32 * 3 + k))
            .map(|k| k as u8 + 1)
            .collect();
        if !have.is_empty() && !dice.one_in(4) {
            n.kept[p] = have[dice.roll(have.len() as u32) as usize];
        }
    }
    if dice.one_in(8) {
        n.kept = [0; 6]; // somebody who lets every tune go
    }
    n.frames = to as u32 * 1000 + n.sat.iter().sum::<u32>() + dice.roll(200 * SECOND);
    n.ignored = dice.roll(3);
    n.followed = dice.roll(3);
    n.wick = match (walk, n.card(3)) {
        _ if to < 2 && walk == 0 => 0,
        (0, true) => 1,
        (0, false) => 2,
        _ => 3,
    };
    n
}

/// An evening by the lane, just before the halt: the orchard has been seen.
pub fn made_up_by_lane(dice: &mut Dice, walk: usize) -> Night {
    let mut n = made_up(dice, 4, walk);
    n.lane = true;
    n.cards &= !(0b111 << 6 | 1 << 10);
    (n.kept[2], n.sat[2], n.seat[2], n.ran[2]) = (0, 0, 0, 0);
    (n.turned[2], n.lifts[2]) = (false, 0);
    (n.lever, n.mitten, n.returned) = (false, false, false);
    if n.kept[3] == 2 {
        n.kept[3] = 0;
    }
    n.met.remove("Tamsin");
    n
}

/// Some evenings before this one. A walker with habits repeats a tune.
pub fn made_up_past(dice: &mut Dice) -> Vec<Night> {
    let walks = [0, 0, 0, 1, 1, 2, 3, 4, 5, 6, 7, 11][dice.roll(12) as usize];
    let mut past: Vec<Night> = (0..walks).map(|w| made_up(dice, 6, w)).collect();
    if dice.one_in(3)
        && let Some(first) = past.first().cloned()
    {
        past.iter_mut().for_each(|n| n.repeat(&first, 6));
        past[0].wick = if past[0].card(3) { 1 } else { 2 };
    }
    past
}

fn flags(n: &Night) -> [u8; 5] {
    let mut f = 0u64;
    let mut set = |name: &str, on: bool| f |= (on as u64) << number(name);
    for (who, flag) in [
        ("Pell", "FL_PELL"),
        ("Ollo", "FL_FROGS"),
        ("Tamsin", "FL_MOLE"),
        ("Bram", "FL_BRAM"),
        ("Quill", "FL_OWL"),
        ("Moss", "FL_MOSS_MET"),
    ] {
        set(flag, n.met(who));
    }
    set("FL_MITTEN", n.mitten);
    set("FL_RETURNED", n.returned);
    set("FL_LAMP", n.lever);
    set("FL_BOAT", n.boat);
    set("FL_KITE", n.kite);
    set("FL_KITE_UP", n.kite);
    set("FL_KITE_OFF", n.kite);
    set("FL_STILL", n.hushed);
    set("FL_LANE", n.lane);
    for (p, t) in n.seat.iter().enumerate() {
        f |= ((*t > 0) as u64) << (number("FL_SEATED") as usize + p);
    }
    f.to_le_bytes()[..5].try_into().unwrap()
}

/// The fields a cartridge would hold after these evenings, in the middle of
/// this one. `place` is where the walk goes on, or none to begin a new one.
pub fn fields(past: &[Night], tonight: &Night, place: Option<u8>) -> Vec<(&'static str, Vec<u8>)> {
    let seconds = |f: [u32; 6]| {
        f.iter()
            .map(|t| (t / SECOND).min(255) as u8)
            .collect::<Vec<u8>>()
    };
    let cards = |n: &Night| n.cards.to_le_bytes()[..3].to_vec();
    let lifts = |n: &Night| {
        n.lifts
            .iter()
            .flat_map(|l| l.to_le_bytes())
            .collect::<Vec<u8>>()
    };
    let album = past.iter().chain([tonight]).fold(0, |a, n| a | n.cards);
    let mut times = vec![0u8; 18];
    let mut ever = [0u8; 5];
    for n in past {
        for (p, k) in n.kept.iter().enumerate().filter(|k| *k.1 > 0) {
            times[p * 3 + *k as usize - 1] += 1;
        }
        ever.iter_mut().zip(flags(n)).for_each(|(e, f)| *e |= f);
    }
    let all = || past.iter().chain([tonight]);
    let any = |f: fn(&Night) -> bool| all().any(f) as u8;
    let facts = any(|n| n.sat.iter().any(|t| *t >= 8 * SECOND))
        | any(|n| n.ran.iter().any(|t| *t >= 9 * SECOND)) << 1
        | any(|n| n.turned.contains(&true)) << 2;
    let mut v = vec![
        ("wAlbum", album.to_le_bytes()[..3].to_vec()),
        ("wWalks", vec![past.len() as u8]),
        ("wTimes", times),
        ("wEverFollowed", vec![all().map(|n| n.followed as u8).sum()]),
        ("wEverIgnored", vec![all().map(|n| n.ignored as u8).sum()]),
        ("wFacts", vec![facts]),
        ("wEverFlags", ever.to_vec()),
        ("wOrigin", vec![past.first().map_or(0, |n| n.wick)]),
        ("wSongCount", vec![past.len().min(8) as u8]),
        (
            "wSongs",
            past.iter().rev().take(8).flat_map(|n| n.kept).collect(),
        ),
        (
            "wSongLifts",
            past.iter().rev().take(8).flat_map(lifts).collect(),
        ),
    ];
    if let Some(l) = past.last() {
        v.extend([
            ("wLastKept", l.kept.to_vec()),
            ("wLastSat", seconds(l.sat)),
            ("wLastHurried", seconds(l.ran)),
            ("wLastLifts", lifts(l)),
            ("wDeeds", vec![l.boat as u8 | (l.kite as u8) << 1]),
            ("wLastCards", cards(l)),
            ("wLastFlags", flags(l).to_vec()),
        ]);
    }
    if let Some(p) = place {
        let mut f = flags(tonight);
        if !past.is_empty() {
            f[number("FL_AGAIN") as usize / 8] |= 1 << (number("FL_AGAIN") % 8);
        }
        let met = if past.is_empty() { tonight.wick } else { 3 };
        v.extend([
            ("wUnderway", vec![1]),
            ("wAtPlace", vec![p]),
            ("wKept", tonight.kept.to_vec()),
            ("wCards", cards(tonight)),
            ("wFlags", f.to_vec()),
            ("wSat", seconds(tonight.sat)),
            ("wHurried", seconds(tonight.ran)),
            ("wTurned", tonight.turned.map(|t| t as u8).to_vec()),
            ("wLifts", lifts(tonight)),
            ("wMet", vec![met]),
            (
                "wSeconds",
                ((tonight.frames / SECOND) as u16).to_le_bytes().to_vec(),
            ),
            ("wFollowed", vec![tonight.followed as u8]),
            ("wIgnored", vec![tonight.ignored as u8]),
        ]);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_is_judged() {
        assert_eq!(unlisted(STORY), Vec::<String>::new());
        let all = lines(STORY);
        assert!(all.len() > 200, "only {} lines read", all.len());
        for l in CLAIMS.iter().map(|c| c.0).chain(PLAIN.iter().copied()) {
            let here = all.iter().any(|a| a == l) || STORY.contains(&format!(": words \"{l}\""));
            assert!(here, "nobody says {l}");
        }
        // Known bad: a new line without a decision.
        let more = format!("{STORY}\n    say \"You always\", \"ring twice.\"\n");
        assert_eq!(unlisted(&more), ["You always ring twice."]);
    }
}
