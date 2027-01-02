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
/// Words that come up outside the story: the telescope, menus, signs.
pub const ELSEWHERE: [&str; 2] = [
    include_str!("../../asm/home/natives.asm"),
    include_str!("../../asm/home/rooms.asm"),
];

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
    /// Steps told tonight of the stories that go on from walk to walk.
    pub told: [u32; 5],
    /// Promised Bram to look, the frogs another night, and nobody the letter.
    pub promise: bool,
    pub later: bool,
    pub let_lie: bool,
    /// Wick was asked into the shell, and is there.
    pub hush: bool,
    /// Wick is up there, saying no.
    pub away: bool,
}

/// The stories, by their first rows, in the order they are told.
pub const TALES: [&[&str]; 5] = [
    &[
        "No swans here.",
        "Found a feather.",
        "Somebody ate the",
        "Don't look.",
        "I call it Swan.",
        "It seems happy.",
        "No geese yet. I",
        "Something honked",
        "This is Goose.",
        "Goose does",
    ],
    &[
        "Gran knitted a",
        "Gran sewed my",
        "Gran asked who",
        "I saw you find",
        "It isn't lost.",
        "Gran made one",
        "Same again next",
        "Gran has started",
        "I tried it on.",
        "Look. Gran made",
    ],
    &[
        "My cousin writes.",
        "Cousin got to",
        "Cousin met a",
        "It was the lamp",
        "Cousin is coming",
        "No cousin yet. I",
        "Knocking, under",
        "Cousin came! Up",
        "Cousin says my",
    ],
    &[
        "Before you I lit",
        "I asked to be a",
        "They said: too",
        "I still look up.",
        "A star wrote",
        "I said I had one.",
        "Another letter.",
        "The view is good.",
        "I said no. It is",
    ],
    &[
        "Chart ten is",
        "I asked the stars",
        "There's a new",
        "That small star",
    ],
];
const PELL: usize = 0;
const BRAM: usize = 1;
const TAMSIN: usize = 2;
const WICK: usize = 3;
const QUILL: usize = 4;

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
    /// Steps of a story told up to now.
    fn told(&self, tale: usize) -> u32 {
        self.past
            .iter()
            .chain([self.tonight])
            .map(|n| n.told[tale])
            .sum()
    }
    /// The next part, on a later evening, and the first of it tonight.
    fn part(&self, tale: usize, n: u32) -> bool {
        !self.past.is_empty() && self.told(tale) == n && self.tonight.told[tale] == 0
    }
    fn found_ever(&self, card: u32) -> bool {
        self.tonight.card(card) || self.ever(|n| n.card(card))
    }
    /// This kind of evening has been before.
    fn again(&self, night: usize) -> bool {
        self.night() == night && self.past.len() > 5
    }
    fn same_song(&self) -> bool {
        self.last(|l| l.kept == self.tonight.kept) && self.tonight.kept != [0; 6]
    }
    fn gaps(&self) -> bool {
        self.tonight.kept.contains(&0) && self.tonight.kept != [0; 6]
    }
    /// The figure the telescope has lost tonight.
    fn lost(&self, figure: usize) -> bool {
        self.past.len() % 4 == figure
    }
    /// Keepsakes go into the album a moment before they are handed over.
    fn every_card(&self) -> bool {
        let all = self
            .past
            .iter()
            .fold(self.tonight.cards, |a, n| a | n.cards);
        all | 0x3f << 18 == 0x7ff_ffff
    }
    fn found_star(&self) -> bool {
        self.tonight.card(12)
    }
    /// The kind that follows tonight.
    fn next_night(&self) -> usize {
        self.past.len() % 5 + 1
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
    ("Under the snow a few apples hold on. Press A: lean.", |n| n.night() == 4),
    ("Only snow now. The tree would like to be left asleep.", |n| n.night() == 4),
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
    ("Left is low. Right is high. Up is the moon, in between.", |n| n.tonight.met("Ollo")),
    ("You know it. Left, Up, Right. We will start small.", |n| n.tonight.met("Ollo")),
    ("Left, Up, Right. The reeds know it. Ask any of them.", |n| n.tonight.met("Ollo")),
    ("As before. Left, Up, Right. Small phrases first.", |n| n.tonight.met("Ollo")),
    ("Left, Up, Right. Watch our chins. They go first.", |n| n.tonight.met("Ollo")),
    ("Lovely. One of us cried. It was the log. Logs do.", |n| n.tonight.choir > 0),
    ("That one goes in. In where? We don't know. In.", |n| n.tonight.choir > 0),
    ("Hear it go out? It comes back at breakfast.", |n| n.tonight.choir > 0),
    ("Good. Now nobody can say we only croak.", |n| n.tonight.choir > 0),
    ("We will hum that until it is worn out. So: Tuesday.", |n| n.tonight.choir > 0),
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
    ("Your kite, still up from last time. It tugs hello.", |n| n.ever(|l| l.kite) && n.kite_up),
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
    ("Only leaves now. The tree would like a rest.", |n| n.tonight.card(9)),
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
    ("There's a swing. Go on. Press A at the bottom.", |n| n.place == 3 && !n.found_ever(11)),
    ("It's fine. I have one warm hand and one pocket.", |n| !n.tonight.returned),
    ("That's it! That's the one! It's still warm!", |n| n.tonight.mitten && !n.ever(|l| l.returned)),
    ("I kept this one on so it would know what to match.", |n| n.tonight.mitten),
    ("Look. Two.", |n| n.tonight.returned && !n.ever(|l| l.returned)),
    // Quill
    ("Ah, a second pair of eyes. I've lost a figure again.", |n| !n.found_star() && n.ever(|l| l.met("Quill"))),
    ("You again, good. I have looked at it too long myself.", |n| n.ever(|l| l.met("Quill"))),
    ("My best assistant! Mine is the only sky that wanders.", |n| n.last(|l| l.card(12))),
    ("There you are. I kept the telescope warm for you.", |n| n.last(|l| l.card(12))),
    ("So THAT is where it goes. I'll draw a little arrow.", |n| n.tonight.card(12)),
    ("Still. Stiller than a picture of it.", |n| n.tonight.hushed),
    // Nan at the door
    ("You are wet right through. Good. The kettle is on.", |n| n.night() == 1),
    ("You are wet, and you sat down in it. Of course.", |n| n.night() == 1 && n.tonight.sat[..4] != [0; 4]),
    ("Shut, but only for show. It is that warm. Hello, you.", |n| n.night() == 2),
    ("Quick, before the leaves get in. Too late. Hello.", |n| n.night() == 3),
    ("Stamp your feet. I saw you come down the bank.", |n| n.night() == 4),
    ("Did you wish? No, don't say. Tell the kettle.", |n| n.night() == 5),
    ("I have kept our places at the end. Bring the song.", |n| !n.past.is_empty()),
    ("I have been saving my ears all day. Come to the water.", |n| !n.past.is_empty()),
    ("You walk past your own front door, to where the lake is.", |n| !n.tonight.door),
    ("There you are. I was behind the door, all ready.", |n| !n.tonight.door),
    // Nan at the end
    ("Six places and not one gap. I counted on my fingers.", |n| n.tonight.kept.iter().all(|k| *k > 0)),
    ("The same tunes as last time. Good. They fit you.", |n| n.last(|l| l.kept == n.tonight.kept) && n.tonight.kept != [0; 6]),
    ("All of it! I had to change hands to keep count.", |n| n.tonight.kept.iter().all(|k| *k > 0)),
    ("From the ferry to my own door. I saw every step.", |n| n.tonight.kept.iter().all(|k| *k > 0)),
    ("Not one hole in it to put a mitten through.", |n| n.tonight.kept.iter().all(|k| *k > 0)),
    ("Six. I have a finger for each, and one for tea.", |n| n.tonight.kept.iter().all(|k| *k > 0)),
    ("That was the whole way home. My ears have sore feet.", |n| n.tonight.kept.iter().all(|k| *k > 0)),
    ("Our old one. I had it on the tip of my tongue.", |n| n.same_song()),
    ("I knew every bend of that. I still held on.", |n| n.same_song()),
    ("Same as last time, and last time I hummed for days.", |n| n.same_song()),
    ("It is worn in now. It has my shape.", |n| n.same_song()),
    ("I asked the kettle for that one. It tries.", |n| n.same_song()),
    ("I heard where you stopped to look. I looked too.", |n| n.gaps()),
    ("You left some air in it. So it can breathe. Good.", |n| n.gaps()),
    ("There was a hole in it, and I could hear the lake.", |n| n.gaps()),
    ("That bit with no tune? I hummed. I hope you heard.", |n| n.gaps()),
    ("Not all of it sang and all of it was you.", |n| n.gaps()),
    ("You brought me the lake, just as it is. I know it.", |n| n.tonight.kept == [0; 6] && n.tonight.lifted() == 0),
    ("Shh. No. That was it. That was all of it. Lovely.", |n| n.tonight.kept == [0; 6] && n.tonight.lifted() == 0),
    ("I heard a fish. I would have missed that, with a tune.", |n| n.tonight.kept == [0; 6] && n.tonight.lifted() == 0),
    ("Just feet. I could listen to feet all night.", |n| n.tonight.kept == [0; 6] && n.tonight.lifted() > 0),
    ("I heard you come all the way. One foot, then a foot.", |n| n.tonight.kept == [0; 6] && n.tonight.lifted() > 0),
    ("Bring Wick in. The moths have been asking.", |n| n.tonight.wick > 0 && !n.tonight.hush),
    ("Come in, you two. One of you glows. No, both.", |n| n.tonight.wick > 0 && !n.tonight.hush),
    ("Light first, then turtle. That's how we do doors.", |n| n.tonight.wick > 0 && !n.tonight.hush),
    ("Straight past. I saw your shell go by the window.", |n| !n.tonight.door),
    ("No knock! I had my hand on the latch and everything.", |n| !n.tonight.door),
    ("I like the quiet parts. That's you looking at things.", |n| n.tonight.kept.contains(&0) && n.tonight.kept != [0; 6]),
    ("Not one note. What a long, lovely quiet. Thank you.", |n| n.tonight.kept == [0; 6] && n.tonight.lifted() == 0),
    ("And your own feet, high and clear all the way through.", |n| n.tonight.lifted() >= 72),
    ("And your own feet, singing high in places. I heard.", |n| n.tonight.lifted() > 0),
    ("And you brought a light with you. Come in, both.", |n| n.tonight.wick > 0 && !n.tonight.hush),
    ("Your song is in the book. Good night.", |n| n.tonight.kept != [0; 6] || n.tonight.lifted() > 0),
    ("One quiet page in the book. Good night.", |n| n.tonight.kept == [0; 6] && n.tonight.lifted() == 0),
    // Wick
    ("The bench again. It is ours now.", |n| n.place == 0 && n.in_seat && n.last(|l| l.seat[0] > 0)),
    ("This is where I found you sitting.", |n| n.place == 1 && n.in_seat && n.past.first().is_some_and(|l| l.wick == 1)),
    ("Same blanket. Same sky. Nearly.", |n| n.place == 4 && n.in_seat && n.last(|l| l.seat[4] > 0)),
    ("You never sat down here last time.", |n| n.last(|l| l.sat[n.place] < SECOND)),
    ("You sat down. That is how I knew.", |n| n.tonight.wick == 1),
    ("I still live here, on paper.", |n| n.place == 1 && n.ever(|l| l.card(3)) || n.tonight.card(3)),
    ("You don't stop much, do you?", |n| n.tonight.sat.iter().all(|t| *t < SECOND) && n.tonight.cards.count_ones() <= 1),
    ("Always this one, from this place.", |n| n.past.len() > 2 && n.tonight.kept[n.place] > 0 && n.every_night(|l| l.kept[n.place] == n.tonight.kept[n.place])),
    ("That tune again! I hoped so.", |n| n.same_tune(0)),
    ("You changed it. I like both.", |n| n.other_tune(0)),
    ("The same reeds, the same tune.", |n| n.same_tune(1)),
    ("You chose another one here before.", |n| n.other_tune(1)),
    ("Our old halt tune. It still fits.", |n| n.same_tune(2)),
    ("Not the one you kept last time.", |n| n.other_tune(2)),
    ("The orchard song, same as last time.", |n| n.same_tune(3)),
    ("You swapped the orchard tune.", |n| n.other_tune(3)),
    ("That hill tune again! It's yours.", |n| n.same_tune(4)),
    ("Another hill tune. Same hill, though.", |n| n.other_tune(4)),
    ("All three cards! I looked too.", |n| n.tonight.found(n.place) == 3),
    ("A mitten, small and red. Whose?", |n| n.tonight.mitten && !n.knows_bram()),
    ("Bram's mitten. I know that red.", |n| n.tonight.mitten && n.knows_bram()),
    ("Bram had two warm hands. Your doing.", |n| n.tonight.returned),
    ("I think your boat beat us home.", |n| n.tonight.boat && n.place == 5),
    ("You ran here last time. Nicer, this.", |n| n.last(|l| l.ran[n.place] >= 4 * SECOND) && n.tonight.ran[n.place] < 4 * SECOND),
    ("We are going very fast. I am small.", |n| n.since_run < 2 * SECOND && n.tonight.ran[n.place] >= 5 * SECOND),
    ("You went back for a look. I like it.", |n| n.tonight.turned[n.place]),
    ("You find your own way. I'll follow.", |n| n.tonight.ignored >= 2),
    ("I won't point. You like to find it.", |n| n.past.iter().chain([n.tonight]).map(|l| l.ignored as i32 - l.followed as i32).sum::<i32>() >= 3),
    ("Nothing from the halt tonight. Yet.", |n| n.place == 2 && n.tonight.found(2) == 0),
    ("All that sky, and no card tonight.", |n| n.place == 4 && n.tonight.found(4) == 0),
    ("No tune from here last time. Listen?", |n| n.last(|l| l.kept[n.place] == 0)),
    ("I know all your footsteps now.", |n| n.past.len() == 5),
    ("Slowly tonight? Or the fast way?", |n| n.place == 0 && n.tonight.ran[0] < 2 * SECOND && n.last(|l| l.ran.iter().any(|r| *r >= 7 * SECOND))),
    ("We could sit down. You like sitting.", |n| n.place == 0 && n.tonight.sat[0] < 2 * SECOND && n.last(|l| l.sat.iter().any(|r| *r >= 7 * SECOND))),
    ("You came back! I was looking out.", |n| n.past.len() == 1),
    ("There's the lamp. I'll be quiet now.", |n| n.place == 5),
    ("Rain! Each drop is a very short song.", |n| n.since_rain < 2 * SECOND),
    ("Cousins of mine. They say little.", |n| n.night() == 2),
    ("Hold on to me. No, I'll hold you.", |n| n.night() == 3),
    ("I melt the snow a little. Sorry.", |n| n.night() == 4),
    ("One fell! Did you see it? I did.", |n| n.since_star < 7 * SECOND),
    ("You told the mill to hush. It did!", |n| n.tonight.hushed),
    ("We can turn round, you know. Always.", |n| n.place > 0),
    ("You dozed off. I kept the light on.", |n| n.tonight.slept),
    ("That's the whole tour. Mind the swans.", |n| n.past.is_empty()),
    ("There aren't any swans. I like to mention them.", |n| n.past.is_empty()),
    ("When one goes by, wave. Press A. They like that.", |n| !n.found_ever(6)),
    ("There's a blanket further on, if you like them falling.", |n| !n.found_ever(14)),
    ("The miller stops at nine. You can hear it stop.", |n| !n.tonight.hushed),
    ("Shh. We are one voice short, and the moon is up.", |n| !n.ever(|l| l.met("Ollo"))),
    ("The last apples hold on. Press A to lean on it.", |n| !n.tonight.card(9)),
    ("A paper kite, tied to its post. Its tail is asleep.", |n| !n.kite_up),
    ("An old boat. On the seat a page of somebody's letter.", |n| !n.tonight.boat),
    ("A bucket of flat stones. HELP YOURSELF, it says.", |n| !n.tonight.card(1)),
    ("Kettle's on. Come in and tell me the rest.", |n| n.tonight.wick == 0 || n.tonight.hush),
    ("Hm. Brave, though.", |n| n.tonight.met("Ollo")),
    ("You can see the lamp from here. It will keep.", |n| n.place == 5 && n.in_seat),
    ("You sit. The reeds decide that you are one of them.", |n| n.place == 1 && n.in_seat),
    // the stories that go on, a step each walk
    ("No swans here. I did see one. It was a bag.", |n| n.part(PELL, 0)),
    ("Found a feather. White. Long. Must be a big pigeon.", |n| n.part(PELL, 1)),
    ("Somebody ate the bread I put out. For the pigeons.", |n| n.part(PELL, 2)),
    ("Don't look. Past the stones. It may hear us.", |n| n.part(PELL, 3) && n.past.len() >= 4),
    ("I call it Swan. I considered other names. Briefly.", |n| n.part(PELL, 4)),
    ("It seems happy. I have started to mention geese.", |n| n.part(PELL, 5)),
    ("Gran knitted a string to join them. I lost that.", |n| n.part(BRAM, 0) && n.tonight.returned),
    ("Gran sewed my name in it. Now when it's lost, I am.", |n| n.part(BRAM, 1) && n.tonight.returned),
    ("Gran asked who finds it. I said a turtle. She knew.", |n| n.part(BRAM, 2) && n.tonight.returned),
    ("I saw you find it. You sat down. You stayed a while.", |n| n.part(BRAM, 3) && n.tonight.returned),
    ("It isn't lost. I put it there. You sit down, then.", |n| n.part(BRAM, 4) && n.tonight.returned),
    ("Gran made one for the bench. I said it was cold.", |n| n.part(BRAM, 5) && n.tonight.returned),
    ("My cousin writes. The tunnel's well. No other news.", |n| n.part(TAMSIN, 0)),
    ("Cousin got to the far end. Found it was also a start.", |n| n.part(TAMSIN, 1)),
    ("Cousin met a light in the tunnel. It was not a train.", |n| n.part(TAMSIN, 2)),
    ("It was the lamp on Cousin's own hat. They are friends.", |n| n.part(TAMSIN, 3)),
    ("Cousin is coming to see me. By tunnel. So: later.", |n| n.part(TAMSIN, 4)),
    ("Before you I lit a keyhole. Dull job.", |n| n.told(WICK) == 0 && n.tonight.told[WICK] == 0),
    ("I asked to be a star. In writing.", |n| n.told(WICK) == 1 && n.tonight.told[WICK] == 0),
    ("They said: too low and too chatty.", |n| n.told(WICK) == 2 && n.tonight.told[WICK] == 0),
    ("I still look up. Not to check. No.", |n| n.told(WICK) == 3 && n.tonight.told[WICK] == 0),
    ("A star wrote back. They have a place.", |n| n.told(WICK) == 4 && n.tonight.told[WICK] == 0),
    ("I said I had one. It walks slowly.", |n| n.told(WICK) == 5 && n.tonight.told[WICK] == 0),
    ("No geese yet. I keep mentioning them.", |n| n.part(PELL, 6)),
    ("Something honked in the night. I said good evening.", |n| n.part(PELL, 7) && n.past.len() >= 8),
    ("This is Goose. It says I sent for it. I did hint.", |n| n.part(PELL, 8) && n.past.len() >= 10),
    ("Goose does tickets now. Mine was old. I had to get off.", |n| n.part(PELL, 9) && n.past.len() >= 12),
    ("Same again next time? I'll lose it properly.", |n| n.part(BRAM, 6) && n.tonight.returned),
    ("Gran has started a spare spare. I had better hurry.", |n| n.part(BRAM, 7) && n.past.len() >= 9),
    ("I tried it on. It is too small. Or I am too Bram.", |n| n.part(BRAM, 8) && n.past.len() >= 12 && n.tonight.returned),
    ("Gran says the bench can have it. It sits the best.", |n| n.told(BRAM) == 9 && n.tonight.told[BRAM] == 1),
    ("I will put it back myself. I know the way there now.", |n| n.told(BRAM) == 9 && n.tonight.told[BRAM] == 1),
    ("Look. Gran made new ones. One each hand. No spares.", |n| n.part(BRAM, 9)),
    ("No cousin yet. I listen at the hole most evenings.", |n| n.part(TAMSIN, 5)),
    ("Knocking, under the platform. I knocked back.", |n| n.part(TAMSIN, 6) && n.past.len() >= 9),
    ("Cousin came! Up through the floor. It is a good hole.", |n| n.part(TAMSIN, 7) && n.past.len() >= 11),
    ("Cousin says my trains are nicer from underneath.", |n| n.part(TAMSIN, 8) && n.past.len() >= 15),
    ("Another letter. It says: still empty.", |n| n.part(WICK, 6) && n.past.len() >= 8),
    ("The view is good. I asked, of what.", |n| n.part(WICK, 7) && n.past.len() >= 11),
    ("It asks so nicely. Three letters. You can't post a no.", |n| n.part(WICK, 8) && n.place == 4),
    ("I am going up to say it. Walk on. I know the way.", |n| n.part(WICK, 8) && n.place == 4),
    ("I said no. It is easier in person. I cried a bit.", |n| n.part(WICK, 8) && n.place == 5 && n.tonight.away),
    ("They left the lamp on up there. With my name on it.", |n| n.told(WICK) == 9),
    ("Nobody walks, up there. Come on. I can smell soup.", |n| n.told(WICK) == 9 && n.place == 5),
    ("Chart ten is done. It is a chart of where I lose them.", |n| n.part(QUILL, 0) && n.past.len() >= 6),
    ("I asked the stars to hold still. One did. Out of spite.", |n| n.part(QUILL, 1)),
    ("There's a new one. Small. I did not lose it. It's new.", |n| n.part(QUILL, 2) && n.told(WICK) >= 9),
    ("That small star is on chart eleven. I wrote: RESERVED.", |n| n.part(QUILL, 3) && n.told(WICK) >= 9),
    // and how they talk once the story is told
    ("Goose is in charge till morning. Ask Goose.", |n| n.told(PELL) >= 10),
    ("Swan and Goose do not speak. I carry messages.", |n| n.told(PELL) >= 10),
    ("I said no swans. I have one. I said one goose. Well.", |n| n.told(PELL) >= 10),
    ("Goose had a word with the lake. It is flatter now.", |n| n.told(PELL) >= 10),
    ("I am learning to honk. Goose says: from the knees.", |n| n.told(PELL) >= 10),
    ("Ticket? No, no. I am not allowed to ask any more.", |n| n.told(PELL) >= 10),
    ("Goose slept on the rope. So we stay. I like it here.", |n| n.told(PELL) >= 10),
    ("A goose. It looks at your ticket. You have none.", |n| n.place == 0 && n.told(PELL) >= 8 && n.past.len() >= 10),
    ("It honks once. You feel you have been stamped.", |n| n.place == 0 && n.told(PELL) >= 8 && n.past.len() >= 10),
    ("HONK, says Goose. Pell says it means good evening.", |n| n.place == 0 && n.told(PELL) >= 8 && n.past.len() >= 10),
    ("Goose is asleep, one eye open. It is the strict eye.", |n| n.place == 0 && n.told(PELL) >= 8 && n.past.len() >= 10),
    ("Cousin does the deep trains. I do these. We meet.", |n| n.told(TAMSIN) >= 9),
    ("Two of us listen. Now we argue about what it was.", |n| n.told(TAMSIN) >= 9),
    ("Cousin keeps the lamp lit for me. I let it. It's warm.", |n| n.told(TAMSIN) >= 9),
    ("We had tea in the tunnel. It echoed. So: two teas.", |n| n.told(TAMSIN) >= 9),
    ("Cousin bowed to a train. The train went very quiet.", |n| n.told(TAMSIN) >= 9),
    ("Mind the hole. We are proud of it. I fell in it twice.", |n| n.told(TAMSIN) >= 9),
    ("Evening! We both said it. We have been practising.", |n| n.told(TAMSIN) >= 9),
    ("You walk in four. I heard you from below. Good feet.", |n| n.told(TAMSIN) >= 7 && n.past.len() >= 11),
    ("I set out in the spring. I came the long way. Down.", |n| n.told(TAMSIN) >= 7 && n.past.len() >= 11),
    ("Lovely dark up here. Is it always this high?", |n| n.told(TAMSIN) >= 7 && n.past.len() >= 11),
    ("The hat? It knows the way. I only hold it up.", |n| n.told(TAMSIN) >= 7 && n.past.len() >= 11),
    ("Two hands, two mittens. It feels like a trick.", |n| n.told(BRAM) >= 10),
    ("I visit the bench. It asks after you. I think. It hums.", |n| n.told(BRAM) >= 10),
    ("Gran has begun a hat. Nobody will say for who.", |n| n.told(BRAM) >= 10),
    ("I have nothing to lose now. It is very restful.", |n| n.told(BRAM) >= 10),
    ("These are blue. In the dark they are red. I checked.", |n| n.told(BRAM) >= 10),
    ("Hold this apple. No. Both hands! That is how I do.", |n| n.told(BRAM) >= 10),
    ("I lost a button. Gran went pale. I found it. Phew.", |n| n.told(BRAM) >= 10),
    ("I can hold on with both now. I go as high as you.", |n| n.told(BRAM) >= 10 && n.tonight.card(11)),
    ("It lives here now: one mitten, red. You sit together.", |n| n.place == 2 && n.told(BRAM) >= 9),
    ("So you are the turtle. You look like a good sit.", |n| n.place == 3 && n.told(BRAM) >= 9 && n.past.len() >= 16),
    ("I knit. They lose. It keeps us both out of trouble.", |n| n.place == 3 && n.told(BRAM) >= 9 && n.past.len() >= 16),
    ("Sit by that mitten now and then. It likes the weight.", |n| n.place == 3 && n.told(BRAM) >= 9 && n.past.len() >= 16),
    ("This one is for a signal post. Don't say I said.", |n| n.place == 3 && n.told(BRAM) >= 9 && n.past.len() >= 16),
    ("That one is mine. Nobody is in it.", |n| n.place == 4 && n.told(WICK) >= 9),
    ("Hello, up there. No. Still no.", |n| n.place == 4 && n.told(WICK) >= 9),
    ("My place looks good from here.", |n| n.place == 4 && n.told(WICK) >= 9),
    ("It blinks at me. I blink back.", |n| n.place == 4 && n.told(WICK) >= 9),
    ("If I were up there who would I tell?", |n| n.told(WICK) >= 9),
    ("A letter came. It only says: hello.", |n| n.told(WICK) >= 9),
    ("I lit a wasp home. It said nothing.", |n| n.told(WICK) >= 9),
    ("That goose stared. I felt read.", |n| n.place == 0 && n.told(PELL) >= 8 && n.past.len() >= 10),
    ("Two moles. One has a lamp. I approve.", |n| n.place == 2 && n.told(TAMSIN) >= 7 && n.past.len() >= 11),
    ("Gran knitted at me very kindly.", |n| n.place == 3 && n.told(BRAM) >= 9 && n.past.len() >= 16),
    // the telescope
    ("Quill lost the Turtle. Look about", |n| n.lost(0) && !n.found_star()),
    ("Tonight the Heron has wandered off.", |n| n.lost(1) && !n.found_star()),
    ("Tonight the Kettle is nowhere at all.", |n| n.lost(2) && !n.found_star()),
    ("Tonight the Boat has slipped away.", |n| n.lost(3) && !n.found_star()),
    ("The Turtle. Found, and staying put.", |n| n.lost(0) && n.found_star()),
    ("The Heron. Found, and less sulky.", |n| n.lost(1) && n.found_star()),
    ("The Kettle. Found, and on the boil.", |n| n.lost(2) && n.found_star()),
    ("The Boat. Found, and tied up well.", |n| n.lost(3) && n.found_star()),
    ("Quill: The Turtle. That one behaves.", |n| !n.lost(0)),
    ("Quill: The Heron. Not lost, sulking.", |n| !n.lost(1)),
    ("Quill: The Kettle. Always there.", |n| !n.lost(2)),
    ("Quill: The Boat. Moored as usual.", |n| !n.lost(3)),
    ("There. Exactly where it is.", |n| !n.found_star()),
    ("Quill: Try further to the right.", |n| !n.found_star()),
    ("Quill: Try further to the left.", |n| !n.found_star()),
    ("Quill: Lower, I should think.", |n| !n.found_star()),
    ("Quill: Higher. It likes a climb.", |n| !n.found_star()),
    // Nan, once every card is up, and the count of walks
    ("That is all of them. Every card there is.", |n| n.every_card()),
    ("I shall need a longer mantelpiece and a wider Nan.", |n| n.every_card()),
    ("Come again anyway. I am not done with the walking.", |n| n.every_card()),
    ("All of your cards are up. The wall stopped leaning.", |n| n.every_card()),
    ("Twenty walks. I have kept count in the flour.", |n| n.past.len() >= 20),
    ("A goose came to tea. It has views on the cake.", |n| n.past.len() >= 21 && n.told(PELL) >= 9),
    // Nan's later letters
    ("Rain again. I have put the bucket under the music.", |n| n.again(1)),
    ("It is so warm that the butter went out for a walk.", |n| n.again(2)),
    ("Found the sock. It was on the weather cock. Keep going.", |n| n.again(3)),
    ("Snow. Both kettles are on. The cat is on the kettles.", |n| n.again(4)),
    ("Stars tonight. I have the window seat warm already.", |n| n.again(5)),
    ("Something came for you. I sent it to Quill by mistake.", |n| n.past.len() >= 9 && !n.ever(|l| l.card(25))),
    ("Somebody waved from the boat. It took a while.", |n| n.past.len() == 14),
    ("Somebody lives under my step now. Slowly.", |n| n.past.len() >= 19),
    ("Pell writes: NO SWAN HERE. Twice. Do go and look.", |n| n.told(PELL) >= 3 && !n.ever(|l| l.card(24))),
    // Pell on later evenings
    ("You rang last time. I have had to polish it.", |n| n.last(|l| l.card(0))),
    ("Bell, bucket and bench, last time. Full marks.", |n| n.last(|l| l.card(0) && l.card(1) && l.card(2))),
    ("Rain again. The lake says it is nobody's fault.", |n| n.again(1)),
    ("Warm. One of those lights asked me the time.", |n| n.again(2)),
    ("I have named some of the leaves. There goes Colin.", |n| n.again(3)),
    ("I made a small ferryman. Already looks tired.", |n| n.again(4)),
    ("Another star in my tea. I drink it faster now.", |n| n.again(5)),
    ("Moss caught the boat. By a nose. It took all night.", |n| (7..14).contains(&n.past.len())),
    ("A paper boat went by last time. It had no ticket.", |n| n.last(|l| l.boat)),
    ("There's a kite on the hill. Yours? I waved to be safe.", |n| n.ever(|l| l.kite)),
    ("A swan. It looks at you as though you were late.", |n| n.place == 0 && n.past.len() >= 4 && n.told(PELL) >= 3 && !n.found_ever(24)),
    ("It has decided you are furniture.", |n| n.place == 0 && n.found_ever(24)),
    ("It is raining. The swan has noticed, and blames you.", |n| n.night() == 1 && n.found_ever(24)),
    ("White on white. It thinks you cannot see it. You nod.", |n| n.night() == 4 && n.found_ever(24)),
    // Ollo and the letter
    ("You said another night. This is another night.", |n| n.last(|l| l.later)),
    // Moss on the way back
    ("Off the boat. The other side is nice and also damp.", |n| n.place == 0 && n.past.len() == 14),
    ("I brought you some weather. It fell off at the bridge.", |n| n.place == 1 && n.past.len() == 15),
    ("The train offered. I said I was in no hurry. It left.", |n| n.place == 2 && n.past.len() == 16),
    ("That apple is still here. So is my trail. Good.", |n| n.place == 3 && n.past.len() == 17),
    ("Up is slower. So I have brought more time.", |n| n.place == 4 && n.past.len() == 18),
    ("Home. I only went to see if I would come back.", |n| n.place == 5 && n.past.len() >= 19 && !n.found_ever(26)),
    ("I live under the step. Third leaf. Do knock.", |n| n.place == 5 && n.found_ever(26)),
    ("I'm not going anywhere. It is taking all day.", |n| n.place == 5 && n.past.len() >= 19),
    // the bench, and Bram
    ("The red mitten. It has BRAM sewn in. It looks proud.", |n| n.told(BRAM) >= 2),
    ("The mitten, right where it was put. You sit anyway.", |n| n.told(BRAM) >= 5),
    ("Small, red, and not lost at all. You take it home.", |n| n.told(BRAM) >= 5),
    ("I've lost my mitten. You know where I lost it.", |n| n.told(BRAM) >= 5),
    ("The bench has it. It was the bench's turn.", |n| n.told(BRAM) >= 5),
    ("Promise? Good. I will stand here and be cold.", |n| n.tonight.met("Bram") && !n.tonight.returned),
    ("That's all right. Might is most of a yes.", |n| n.tonight.met("Bram") && !n.tonight.returned),
    ("You said you'd look. It's fine. I said I'd wait.", |n| n.last(|l| l.promise && !l.returned)),
    ("You said you'd look, and you did! So. It's gone.", |n| n.last(|l| l.promise && l.returned)),
    ("It was here a walk ago. I think it misses the bench.", |n| n.last(|l| l.returned)),
    ("You swung! I saw feet over the wall. All four.", |n| n.tonight.card(11)),
    ("I put an apple in the other one. It isn't a hand.", |n| !n.tonight.returned),
    ("This hand asked where the other one goes at night.", |n| !n.tonight.returned),
    ("There it is! Hello left one. You came by turtle.", |n| n.tonight.mitten && n.ever(|l| l.returned)),
    ("Left one! Where have you been? No, let it rest.", |n| n.tonight.mitten && n.ever(|l| l.returned)),
    ("Look. Still two.", |n| n.tonight.returned && n.ever(|l| l.returned)),
    ("This one is waving at that one.", |n| n.tonight.returned && n.ever(|l| l.returned)),
    // Tamsin
    ("You pulled it well last time. I oiled it. I think.", |n| n.last(|l| l.lever) && !n.tonight.lever),
    ("They waved? I felt the windows go by. Warm ones.", |n| n.tonight.card(6)),
    ("Rain on the rails. Each one is tuned to something else.", |n| n.night() == 1),
    ("Warm rails sing flat. I have written to them.", |n| n.night() == 2),
    ("Leaves on the line they say. I say: on my hat.", |n| n.night() == 3),
    ("Snow. Trains come in on tiptoe. You have to listen.", |n| n.night() == 4),
    ("Stars falling, are they? Nobody asked for a signal.", |n| n.night() == 5),
    ("Only the trail now. It goes on down the post.", |n| n.tonight.card(25)),
    ("Under Quill's note is a card for you. It has a trail.", |n| n.past.len() >= 9 && !n.ever(|l| l.card(25))),
    // Quill
    ("You found it last time. I drew an arrow. It's gone.", |n| n.last(|l| l.card(12))),
    ("You lay on the blanket. I have put you on a map.", |n| n.tonight.card(14)),
    ("Found. I told it you were coming. It hid better.", |n| n.tonight.card(12)),
    ("There! It says it is sorry. Hm. Look at it.", |n| n.tonight.card(12)),
    ("I shall pin it down. Chart ten: one sky, one pin.", |n| n.tonight.card(12)),
    ("You stopped the mill. Good. It turned my pages.", |n| n.tonight.hushed),
    ("I drew the snow by mistake. It is my best chart yet.", |n| n.night() == 4),
    // Nan at the door and after
    ("Wet again. I have put a towel where you drip.", |n| n.again(1)),
    ("Too warm to knit. I have been ready since noon.", |n| n.again(2)),
    ("I swept twice. The leaves think it is a game.", |n| n.again(3)),
    ("Snow on your shell. Leave it. It suits you.", |n| n.again(4)),
    ("I counted nine and left the rest for you. Hello.", |n| n.again(5)),
    ("Now then. Did you bring me one? Come and sit out there.", |n| n.past.is_empty()),
    ("A train blew, and I thought: that's a good third bell.", |n| n.tonight.lever),
    ("The mill stopped. I thought: there you are, then.", |n| n.tonight.hushed),
    ("I can see a kite from the sink. Now I wash up slowly.", |n| n.kite_up),
    ("Word is, somebody has two mittens. Word is, you.", |n| n.tonight.returned),
    ("You look rested. Nodded off on the way? Very good.", |n| n.tonight.slept),
    ("A paper boat came in first. I gave it a biscuit.", |n| n.tonight.boat),
    ("No tunes at all. Only you, walking. I liked that.", |n| n.tonight.kept == [0; 6] && n.tonight.lifted() > 0),
    ("Wick too? Good. I put out the small saucer.", |n| n.tonight.wick > 0 && !n.tonight.hush),
    ("In, both of you. The soup has been very patient.", |n| n.tonight.wick > 0 && !n.tonight.hush),
    ("It smells of rain for next time. Come anyway.", |n| n.next_night() == 1),
    ("Next time will be warm. The small lights come out.", |n| n.next_night() == 2),
    ("The wind is going round. Next time, hold on to things.", |n| n.next_night() == 3),
    ("I can smell snow. Next time, bring the thick shell.", |n| n.next_night() == 4),
    ("The stars are loose. Next time one or two drop.", |n| n.next_night() == 5),
    ("Pell sends word: NO SWANS AT ALL. I'd go and look.", |n| n.past.len() >= 3 && n.told(PELL) >= 3 && !n.found_ever(24)),
    ("The post is slow. Something of yours is at Quill's.", |n| n.past.len() >= 8 && !n.found_ever(25)),
    ("The far boat is in next time. There is a snail on it.", |n| n.past.len() == 13),
    ("There's a trail on the path. It is nearly here.", |n| n.past.len() >= 17 && !n.found_ever(26)),
    // Wick on later evenings
    ("Three walks. That is a habit now.", |n| n.place == 0 && n.past.len() == 2),
    ("I bet a moth you'd come. It owes me.", |n| n.place == 0 && n.past.len() == 3),
    ("Fifth walk. I have stopped counting.", |n| n.place == 0 && n.past.len() == 4),
    ("Moss made it. Say it slowly.", |n| n.place == 0 && n.past.len() == 6),
    ("We could just stay here. No? Fine.", |n| n.place == 0 && n.past.len() == 8),
    ("Ten walks. My feet would be sore.", |n| n.place == 0 && n.past.len() == 9),
    ("Eleven. I ran out of legs to count.", |n| n.place == 0 && n.past.len() == 10),
    ("I was early today. So was the dark.", |n| n.place == 0 && n.past.len() == 11),
    ("Is it far? Good. I like it far.", |n| n.place == 0 && n.past.len() == 12),
    ("Sit with me a bit longer tonight?", |n| n.place == 0 && n.past.len() == 13),
    ("I slept in. Lights do not have a bed.", |n| n.place == 0 && n.past.len() == 15),
    ("Your left feet are louder. Both.", |n| n.place == 0 && n.past.len() == 16),
    ("I said hello to a lamp. It was shy.", |n| n.place == 0 && n.past.len() == 17),
    ("I know this plank. It knows you.", |n| n.place == 0 && n.past.len() == 18),
    ("Did I say I like this part? I do.", |n| n.place == 0 && n.past.len() == 20),
    ("Off we go. I will count the trees.", |n| n.place == 0 && n.past.len() == 21),
    ("Somebody got off the boat. Slowly.", |n| n.place == 0 && n.past.len() == 14),
    ("Twenty. You may be a regular.", |n| n.place == 0 && n.past.len() == 19),
    ("Pell waved. I did too. Small wave.", |n| n.place == 0),
    ("Is that a swan? I won't tell Pell.", |n| n.place == 0 && n.past.len() >= 4 && n.told(PELL) >= 3),
    ("The swan looked at me. I went out.", |n| n.place == 0 && n.found_ever(24)),
    ("Your half of the bench is bigger.", |n| n.place == 0 && n.in_seat),
    ("I was waiting here for a moth. Well.", |n| n.place == 1 && n.in_seat),
    ("The next train is late. So are we.", |n| n.place == 2 && n.in_seat),
    ("I like that star. No, that's a mill.", |n| n.place == 4 && n.in_seat),
    ("Nan can see us. She is pretending.", |n| n.place == 5 && n.in_seat),
    ("That letter is still not posted.", |n| n.place == 1 && n.last(|l| l.let_lie && !l.boat) && !n.tonight.boat),
    ("You sailed a whole letter. Bold.", |n| n.last(|l| l.boat)),
    ("Bench first? I know how it goes.", |n| n.place == 2 && n.last(|l| l.card(8))),
    ("The swing again? I'll hold the air.", |n| n.last(|l| l.card(11))),
    ("Your kite stayed up. So would I.", |n| n.ever(|l| l.kite) && n.kite_up),
    ("The mill still talks about you.", |n| n.last(|l| l.hushed)),
    ("If I hiss, it is only the rain.", |n| n.again(1) && n.since_rain < 2 * SECOND),
    ("My cousins again. Act natural.", |n| n.again(2)),
    ("That leaf was faster than you.", |n| n.again(3)),
    ("Snow. Everything is pretending.", |n| n.again(4)),
    ("I don't wish on them. We've met.", |n| n.again(5)),
    // said in turn, so that nothing comes round again too soon
    ("The mitten. You move over, so that it can sit too.", |n| n.place == 2 && n.ever(|l| l.card(8))),
    ("There is a mitten between you and the arm rest.", |n| n.place == 2 && n.ever(|l| l.card(8))),
    ("The mitten is a bit warm. So was the seat.", |n| n.place == 2 && n.ever(|l| l.card(8))),
    ("A mitten. It waits the way you wait for a train.", |n| n.place == 2 && n.ever(|l| l.card(8))),
    ("You pat the bench. One of the boards is a mitten.", |n| n.place == 2 && n.ever(|l| l.card(8))),
    ("Two! I count them every time. I like how it comes out.", |n| n.tonight.mitten && n.ever(|l| l.returned)),
    ("It is warm. You walked it here. I can tell.", |n| n.tonight.mitten && n.ever(|l| l.returned)),
    ("Hello, hand. Look who is back. They have missed it.", |n| n.tonight.mitten && n.ever(|l| l.returned)),
    ("Back again! It has seen more of the world than me.", |n| n.tonight.mitten && n.ever(|l| l.returned)),
    ("I clap now. Listen to that. Nothing. So soft.", |n| n.tonight.returned && n.ever(|l| l.returned)),
    ("Which one was it? They won't tell me. They stick.", |n| n.tonight.returned && n.ever(|l| l.returned)),
    ("I am holding my own hand. It was my turn.", |n| n.tonight.returned && n.ever(|l| l.returned)),
    ("I have told this one what it missed. All of it.", |n| n.tonight.returned && n.ever(|l| l.returned)),
    ("I keep this hand under a knee. It is a good knee.", |n| !n.tonight.returned),
    ("If I pull my sleeve down, it is nearly a mitten.", |n| !n.tonight.returned),
    ("I found a warm stone. Then it was a cold stone.", |n| !n.tonight.returned),
    ("My pocket has a hole. So that hand gets to look out.", |n| !n.tonight.returned),
    ("This one is tired. It is doing the work of two.", |n| !n.tonight.returned),
    ("I wave with this hand. The other one just nods.", |n| !n.tonight.returned),
    ("I called it. It is not that sort of a mitten.", |n| !n.tonight.returned),
    ("No mitten. I have asked the apples. They fell silent.", |n| !n.tonight.returned),
    ("I looked up, too. You never know with mittens.", |n| !n.tonight.returned),
    ("A mole had a look. Kind. But, well. A mole.", |n| !n.tonight.returned),
    ("Oh no. Gone. I am so surprised. Look at my face.", |n| n.told(BRAM) >= 5 && !n.tonight.returned),
    ("It is out. It said it would be back by supper.", |n| n.told(BRAM) >= 5 && !n.tonight.returned),
    ("I was very careful tonight. I lost it on the first try.", |n| n.told(BRAM) >= 5 && !n.tonight.returned),
    ("One hand. Count them. I can do this all evening.", |n| n.told(BRAM) >= 5 && !n.tonight.returned),
    ("That's the one! It was under us all the time.", |n| n.ever(|l| l.card(4))),
    ("All of it! Now the moon can go to bed if it likes.", |n| n.ever(|l| l.card(4))),
    ("Listen. Even the reeds stopped to hold it up.", |n| n.ever(|l| l.card(4))),
    ("We felt that one in the knees.", |n| n.ever(|l| l.card(4))),
    ("Once is right. To sing it twice is showing off.", |n| n.ever(|l| l.card(4))),
    ("There is a hole in the song. It is shaped like you.", |n| n.ever(|l| l.card(4))),
    ("Cold feet, warm throats. Come and stand in the gap.", |n| n.ever(|l| l.card(4))),
    ("Ready? We are. We have been since Tuesday.", |n| n.ever(|l| l.card(4))),
    ("The moon asked for the long one. We said: with whom?", |n| n.ever(|l| l.card(4))),
    ("I went to the door today. I may go back on Friday.", |n| n.place == 5 && n.found_ever(26)),
    ("You were quick. I had only just said you were coming.", |n| n.place == 5 && n.found_ever(26)),
    ("I have met a leaf. We are taking it slowly.", |n| n.place == 5 && n.found_ever(26)),
    ("Across the water they have a step too. Not mine.", |n| n.place == 5 && n.found_ever(26)),
    ("I was going to say something. Come by tomorrow.", |n| n.place == 5 && n.found_ever(26)),
    ("Nan brings crumbs. One does me until the autumn.", |n| n.place == 5 && n.found_ever(26)),
    ("There. It was not lost. It was being elsewhere.", |n| n.tonight.card(12)),
    ("You found it. I had it under my thumb. All day.", |n| n.tonight.card(12)),
    ("I knew the knock. You always knock. It is your house.", |n| n.tonight.door),
    ("You sit. I bring the cups. That is how we do it.", |n| !n.tonight.door),
    ("I can take a hint. It is nicer out here.", |n| !n.tonight.door),
    ("Move up a bit. No, that's a bit much. There.", |n| !n.tonight.door),
    // the six keepsakes, as they are handed over
    ("Company", |n| n.tonight.wick > 0),
    ("Every corner", |n| (0..5).any(|p| n.tonight.found(p) == 3)),
    ("Five good seats", |n| SEATS.iter().zip(n.tonight.seat).all(|(s, t)| s.is_none() || t >= 2 * SECOND)),
    ("The same song", |n| n.past.iter().rev().take(8).any(|l| l.kept == n.tonight.kept) && n.tonight.kept != [0; 6]),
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
    "A bell, a bucket of stones, a bench at the end.",
    "It swings a while after you let go.",
    "Across the water, another bell answers.",
    "It skips away into the dark, and the rings come back.",
    "Plop. The lake has one more stone.",
    "A fish jumped, and for a moment there were two moons.",
    "I'm Wick. Very small, but I go a long way.",
    "May I come? Select tells me to hush.",
    "Select tells me to hush, if you like.",
    "Left is low. Up is middle. Right is high. Watch us.",
    "We sing, then you sing it back. Yes?",
    "Left low, then Up, Right high. Watch.",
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
    "A signal lever. Listen for three bells, then A.",
    "Down the line a lamp turns over. All clear.",
    "On the third! Everyone is early at first.",
    "That was the third going by. A little sooner.",
    "You keep the small one. Small ones are always best.",
    "A note: GONE UP THE HILL. SUPPER IS IN THE OVEN. Q.",
    "You put the note back just as it was.",
    "A plank, two ropes, and a kind old branch.",
    "Press A each time you pass the bottom.",
    "For a moment you can see the whole way home.",
    "You sway to a stop. That was nice too.",
    "It climbs to the end of its string, and looks about.",
    "It will still be up there when you come by again.",
    "Careful of the charts. Well, no, they're wrong.",
    "I lose a figure every night. Look, and A asks me.",
    "You step back. The sky goes on being up there.",
    "You lie back. Keep count of them if you like.",
    "Exactly so. Quill got a different number.",
    "Or was it? They were quick.",
    "A wall the right height to lean on. Hold A and hush.",
    "The sails stop, and stay stopped. The grass thinks.",
    "The mill creaks on. Hold A until it forgets you.",
    "Two cups on the table. One is yours.",
    "I heard you on the path. Nobody else walks like that.",
    "I have blanket and cup. You bring the song. Come on.",
    "I will remember it for you. Good night.",
    "Your steps sing. Hold Up to lift them.",
    "START: your song so far, or a rest. Off you go.",
    "Off you go. I have a rope to look at.",
    "We'll be here. It is our log.",
    "My cousin inspects tunnels. We are very proud.",
    "Go on to the end, and sit. Songs carry best there.",
    "There. Let's hear it, then. All of it, ferry first.",
    "Come and sit out at the end.",
    "Eleven so far. Or one, eleven times. I must ask it.",
    "A cloud sat on chart six. I have drawn the cloud.",
    "The moon is on no chart of mine. Too easy, I said once.",
    "I named a star for you. It set early. No offence meant.",
    "There is soup. It is yesterday's. It got better.",
    "I moved your chair nearer. Then back. It knows best.",
    "The cat walked as far as the gate. That is your job.",
    "A moth read this first. It says you may come.",
    "I can't find the good spoon. Look up now and then.",
    "I can see the lake from here, and no you on it yet.",
    "Hold A to lean back. Let go when the stone glints.",
    "Hold A. Let go when the stone glints.",
    "A note: BACK SOON. THE SKY IS LATE AGAIN. Q.",
    "A note: I OWE THE MOON A SHILLING. DON'T ASK. Q.",
    "A note: PENCILS! WHO HAS THEM? OH. I HAVE. Q.",
    "A note: IF LOST, RETURN SKY TO THE HILL. Q.",
    "A note: NO POST. THIS IS THE POST. SORRY. Q.",
    "A note: COUNTED THEM ALL. LOST COUNT. HAPPY. Q.",
    "Evening. The lake asked who is up. I said: a friend.",
    "Mind the third plank. It is shy.",
    "I heard you before the boat did.",
    "There you are. I had the rope ready to wave with.",
    "Good evening. One passenger, no hurry. Perfect.",
    "You again. I keep a plank dry for you. That one.",
    "Those are your feet. I had you at the last bend.",
    "Evening. Two late and one early. So all on time.",
    "Shh. There is one far off. No. That was my stomach.",
    "Sit if you like. The platform does the standing.",
    "Evening. I was just telling the lever about you.",
    "I tell the days by what you smell of. Lake, so far.",
    "Careful. I have just tidied. It is worse now.",
    "Evening. Up there it is all exactly as I feared.",
    "Mind the tripod. It has opinions. So has the wind.",
    "Oh good. Hold this pencil. No. Give it back. Thanks.",
    "Somebody moved the sky. I have not accused anybody.",
    "I was not asleep. I was looking at the inside.",
    "So that is you and me and the sky. I call it a team.",
    "The window is all steam. Somebody drew a turtle.",
    "A chair with wool on it, and a dent the size of Nan.",
    "A list: MILK. TEA. TURTLE. The last one is not ticked.",
    "The lamp is turned up as far as lamps go.",
    "The cat looks at you, then at the door. Well?",
    "There you are. I had just thought of you. All day.",
    "Wipe your feet. All four. I shall wait.",
    "In or out, the cat has asked. I said you would know.",
    "Mind the step. I never did, and now look at me.",
    "You let the whole evening in. Good. I was all out.",
    "I tried the jetty twice. It holds a Nan.",
    "Bring it along to the end. I carry the cups.",
    "Out we go. Songs go stale indoors.",
    "I have my shawl on. So you may play the long way.",
    "Sit close. From the ferry, please. No skipping.",
    "Now. I have hummed nothing all day, so there is room.",
    "Ready? The lake is listening. So is the kettle.",
    "Let me get my ears out. There. From the beginning.",
    "Go on, then. I will look at the water and listen.",
    "START ends the song early. There is no hurry.",
    "Come in. I lit the fire an hour ago. It wants company.",
    "You carry the cups and I'll carry the rest of it.",
    "In we go. Mind the cat. It is being a rug.",
    "Supper. Sit. You can tell me with your mouth full.",
    "Good. Now my feet are cold, and that is your doing.",
    "Listen and watch",
    "You sing. A: again Left   Up   Right",
    "Listen for three bells, then A",
    "Three Four Five Six",
    "The Ferry Bridge Lamps coming on",
    "The Reeds Mind the planks",
    "The Night Halt Trains by request",
    "The Orchard Please shut gate",
    "Windmill Hill All of the sky",
    "The Lake House Somebody is in",
    "The Ferry Bridge Right: walk home",
    "Walk home Postcards Songs",
    "Walk on New walk Postcards Songs",
    "Walk on My song so far Save and rest",
    "My song so far",
    "Walk",
    "All of it",
    "quiet",
    "A Hear it  B Back",
    "A Hear B Back < >",
    "All kept. You walk on next time from",
    "of 27",
    "B Back",
    "Ferry",
    "Reeds",
    "Halt",
    "Trees",
    "Hill",
    "House",
    "A Take",
    "B Keep",
    "Hear < old  new >",
    "The last seat. Sit to end the walk.",
    "Exactly so. You counted, and they held still for it.",
    "Every one of them. Somebody ought to write it down.",
    "Right again. The sky looks a little put out.",
    "Just so. No more, no fewer. One had a tail.",
    "Correct. Nobody is keeping score, but correct.",
];

/// Every line of the story, its rows joined by spaces.
pub fn lines(source: &str) -> Vec<String> {
    source
        .lines()
        .filter_map(|l| {
            let t = l.trim();
            let rest = t
                .strip_prefix("say ")
                .or_else(|| t.strip_prefix("small "))
                .or_else(|| t.strip_prefix("Line")?.split_once(": line ").map(|p| p.1))?;
            Some(quoted(rest))
        })
        .collect()
}

/// Everything Wick says while walking along.
pub fn wick_lines() -> Vec<String> {
    let wick = STORY.lines().filter(|l| l.starts_with("Line"));
    wick.flat_map(lines).collect()
}

fn quoted(l: &str) -> String {
    l.split('"')
        .skip(1)
        .step_by(2)
        .collect::<Vec<_>>()
        .join(" ")
}

/// Words written down as plain data, outside the story.
pub fn captions(source: &str) -> Vec<String> {
    source
        .lines()
        .filter_map(|l| {
            let (name, rest) = l.split_once(": db \"")?;
            let word = name.chars().all(|c| c.is_alphanumeric() || c == '.');
            word.then(|| quoted(&format!("\"{rest}")).trim().to_string())
        })
        .filter(|l| l.chars().any(|c| c.is_alphabetic()))
        .collect()
}

/// The two answers of every question, as they stand on the paper.
fn answers(source: &str) -> Vec<String> {
    source
        .lines()
        .filter_map(|l| l.trim().strip_prefix("ask "))
        .map(|l| {
            let w: Vec<&str> = l.split('"').skip(1).step_by(2).collect();
            format!("A {} B {}", w[0], w[1])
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
        .chain(captions(source))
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
    /// The words on the paper, and for how many frames nothing was added.
    standing: (String, u32),
    /// Questions. The answer is judged by the button, not by what follows.
    asked: BTreeSet<String>,
    /// What Wick says on the way.
    light: BTreeSet<String>,
    /// A sheet is up, and there have been words under its first line.
    sheet: Option<bool>,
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
        for l in [STORY].iter().chain(&ELSEWHERE).flat_map(|s| unlisted(s)) {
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
            standing: Default::default(),
            // Of a longer list the sheet is read as far as the third row.
            asked: answers(STORY)
                .into_iter()
                .chain(ELSEWHERE.iter().flat_map(|s| s.lines()).map(|l| {
                    let w = l.split('"').skip(1).step_by(2).take(3);
                    w.collect::<Vec<_>>().join(" ")
                }))
                .collect(),
            light: wick_lines().into_iter().collect(),
            sheet: None,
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
                self.kite_up = false;
            }
        } else if !flat {
            self.walked(place, x, byte("wPose"), buttons, byte("wFrozen") == 1);
            let t = &mut self.tonight;
            let at = s.at("wKept") - 0xc000;
            t.kept.copy_from_slice(&w[at..at + 6]);
            t.hush = byte("wWickHome") == 1;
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
        } else if byte("wFade") == 0 && native == 0 && !(18..24).contains(&byte("wCardNow")) {
            // A postcard fills the screen. Some are given for something done.
            let t = &mut self.tonight;
            t.cards |= 1 << byte("wCardNow");
            t.boat |= t.card(5);
            t.lever |= t.card(7);
            t.hushed |= t.card(13);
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
        if flat || byte("wFade") > 0 {
            self.sheet = None;
        } else {
            self.blank(c, byte("wPaperY"));
        }
        self.read(c, byte("wPaperY"));
        if buttons & pad::B != 0 {
            match self.standing.0.as_str() {
                "A Fold it B Leave it" => self.tonight.let_lie = true,
                "A Once more B Another night" => self.tonight.later = true,
                _ => {}
            }
        }
    }

    /// A sheet that comes up has to have words on it before it goes again. A
    /// name alone looks like a fault.
    fn blank(&mut self, c: &Console, paper: u8) {
        if paper < 144 {
            let Some(map) = c.peek(0x9c20, 96) else {
                return;
            };
            *self.sheet.get_or_insert(false) |= map.iter().any(|t| (129..220).contains(t));
        } else if self.sheet.take() == Some(false) {
            self.wrong
                .push(format!("a sheet with no words in place {}", self.place));
        }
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
        if self.standing.0 == text {
            self.standing.1 += 1;
        } else {
            self.standing = (text.clone(), 0);
        }
        let known = self.known.contains_key(&text);
        // Letters come one or two frames apart. What stands for a second is all
        // there is, and somebody has to have judged it, wherever it came from.
        if self.standing.1 == SECOND && !known && !text.is_empty() && !self.asked.contains(&text) {
            self.wrong.push(format!("nobody has judged \"{text}\""));
        }
        if text != self.showing && known {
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
            kite_up: self.kite_up || self.past.iter().any(|n| n.kite),
        };
        // Nothing is said by somebody who is not there.
        let far = self.tonight.away && self.light.contains(text);
        if let Some(holds) = self.known.get(text)
            && (far || holds.is_some_and(|h| !h(&now)))
        {
            self.wrong.push(format!(
                "\"{text}\" in place {} on walk {}, {} ignored, {} followed, {:?} {:b}, told {:?}, sang {:x?}",
                self.place,
                self.past.len() + 1,
                self.tonight.ignored,
                self.tonight.followed,
                self.tonight.sat,
                self.tonight.cards,
                [0, 1, 2, 3, 4].map(|t| now.told(t)),
                self.tonight.lifts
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
            "That's the one! It",
            "All of it! Now the",
            "Listen. Even the",
            "We felt that one",
            "Once is right. To",
            "Better every time.",
            "Lovely. One of us",
            "That one goes in.",
            "Hear it go out?",
            "Good. Now nobody",
            "We will hum that",
        ]) {
            t.choir += 1;
        } else if is(&[
            "Something soft",
            "You know it before",
            "The red mitten",
            "The mitten, right",
            "Small, red, and",
            "The mitten. You",
            "There is a mitten",
            "The mitten is a",
            "A mitten. It waits",
            "You pat the bench.",
        ]) {
            t.mitten = true;
        } else if is(&[
            "I kept this one on",
            "There it is! Hello",
            "Left one! Where",
            "Two! I count them",
            "It is warm. You",
            "Hello, hand. Look",
            "Back again! It has",
        ]) {
            (t.mitten, t.returned) = (false, true);
        } else if is(&["It climbs to the"]) {
            t.kite = true;
            self.kite_up = true;
        } else if is(&["Your kite, still"]) {
            t.kite = true;
        } else if is(&["Promise?"]) {
            t.promise = true;
        } else if is(&["I am going up to"]) {
            t.away = true;
        }
        for (tale, steps) in t.told.iter_mut().zip(TALES) {
            *tale += is(steps) as u32;
        }
        t.away &= !is(&["I said no. It is"]);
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

/// What was told on this evening of the stories that go on, and the three
/// things that only a later evening has. `to` is the first place not reached.
pub fn told(dice: &mut Dice, past: &[Night], n: &mut Night, to: usize) {
    let walk = past.len();
    let sum = |t: usize| past.iter().map(|l| l.told[t]).sum::<u32>();
    let ever = |f: fn(&Night) -> bool| past.iter().any(f);
    n.promise = n.met("Bram") && !ever(|l| l.met("Bram")) && dice.one_in(2);
    n.later = n.met("Ollo") && dice.one_in(4);
    n.let_lie = to > 1 && !n.boat && dice.one_in(3);
    let swan = walk >= 4 && sum(PELL) >= 3;
    let pell = match sum(PELL) {
        3 => swan,
        7 => walk >= 8,
        8 => walk >= 10,
        9 => walk >= 12,
        n => n < 10,
    };
    let tamsin = match sum(TAMSIN) {
        6 => walk >= 9,
        7 => walk >= 11,
        8 => walk >= 15,
        n => n < 9,
    };
    // Once the mitten has come to rest, nobody loses it any more.
    if sum(BRAM) >= 9 {
        (n.mitten, n.returned) = (false, false);
        n.cards &= !(1 << 10);
        n.cards |= (n.met("Bram") as u32) << 10;
    }
    let bram = match sum(BRAM) {
        7 => n.returned && walk >= 9,
        8 => n.returned && walk >= 12,
        9 => n.met("Bram"),
        t => n.returned && ever(|l| l.returned) && t < 7,
    };
    let wick = match sum(WICK) {
        6 => walk >= 8,
        7 => walk >= 11,
        // It goes up on the hill and is back by the lake house.
        8 => walk >= 13 && to > 5,
        t => t < 8,
    };
    let quill = match sum(QUILL) {
        2 => walk >= 14 && sum(WICK) >= 9,
        3 => walk >= 17,
        t => t < 4,
    };
    n.told = [
        n.met("Pell") && walk > 0 && pell,
        bram,
        n.met("Tamsin") && ever(|l| l.met("Tamsin")) && tamsin,
        to > 4 && n.wick > 0 && wick && dice.one_in(2),
        n.met("Quill") && ever(|l| l.met("Quill")) && walk >= 6 && quill,
    ]
    .map(u32::from);
    n.away = to == 5 && walk >= 13 && n.wick > 0 && sum(WICK) == 8;
    n.cards |= ((to > 0 && swan && !dice.one_in(3)) as u32) << 24;
    let quill = to > 3 && !n.lane;
    n.cards |= ((quill && walk >= 9 && !dice.one_in(3)) as u32) << 25;
    n.cards |= ((to > 5 && walk >= 19 && dice.one_in(2)) as u32) << 26;
}

/// Some evenings before this one. A walker with habits repeats a tune.
pub fn made_up_past(dice: &mut Dice) -> Vec<Night> {
    let walks = [
        0, 0, 0, 1, 1, 2, 3, 4, 5, 6, 7, 11, 2, 4, 5, 8, 9, 10, 14, 20,
    ];
    let walks = match walks[dice.roll(20) as usize] {
        11 => 11 + dice.roll(3) as usize,
        14 => 14 + dice.roll(5) as usize,
        20 => 19 + dice.roll(7) as usize,
        n => n,
    };
    // Some always stop to talk, and hear every story to its end.
    let talker = dice.one_in(2);
    let mut past: Vec<Night> = vec![];
    for w in 0..walks {
        let mut n = made_up(dice, 6, w);
        if talker {
            n.met
                .extend(["Pell", "Tamsin", "Bram", "Quill"].map(String::from));
            n.cards |= 1 << 8 | 1 << 10;
            (n.mitten, n.returned) = (false, true);
            n.sat[2] = n.sat[2].max(4 * SECOND);
            n.seat[2] = n.seat[2].max(4 * SECOND);
        }
        told(dice, &past, &mut n, 6);
        if talker && n.wick > 0 && n.told[WICK] == 0 {
            // They take their time, so Wick gets round to it as well.
            let t: u32 = past.iter().map(|l| l.told[WICK]).sum();
            let from = [0, 0, 0, 0, 0, 0, 8, 11, 13, 999][t as usize];
            n.told[WICK] = (w >= from) as u32;
        }
        past.push(n);
    }
    if dice.one_in(3)
        && let Some(first) = past.first().cloned()
    {
        let mut told = 0;
        for n in &mut past {
            n.repeat(&first, 6);
            n.mitten &= told < 9;
            told += n.told[BRAM];
        }
        past[0].wick = if past[0].card(3) { 1 } else { 2 };
    }
    past
}

fn flags(n: &Night) -> [u8; 7] {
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
    set("FL_LATER", n.later);
    set("FL_PROMISE", n.promise);
    set("FL_LET_LIE", n.let_lie);
    set("FL_LIGHT_TALE", n.told[WICK] > 0);
    set("FL_AWAY", n.away);
    set("FL_CARD_POST", n.card(25));
    for (p, t) in n.seat.iter().enumerate() {
        f |= ((*t > 0) as u64) << (number("FL_SEATED") as usize + p);
    }
    f.to_le_bytes()[..7].try_into().unwrap()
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
    let mut ever = [0u8; 7];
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
        ("wEverFlags", ever[..5].to_vec()),
        ("wEverMore", ever[5..].to_vec()),
        ("wAlbumMore", vec![(album >> 24) as u8]),
        (
            "wTales",
            (0..4)
                .map(|t| all().map(|n| n.told[t] as u8).sum())
                .collect(),
        ),
        (
            "wTaleQuill",
            vec![all().map(|n| n.told[QUILL] as u8).sum::<u8>()],
        ),
        ("wEvening", vec![past.len() as u8 + 1]),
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
            (
                "wDeeds",
                vec![l.boat as u8 | (past.iter().any(|n| n.kite) as u8) << 1],
            ),
            ("wLastCards", cards(l)),
            ("wLastFlags", flags(l)[..5].to_vec()),
            ("wLastMore", flags(l)[5..].to_vec()),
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
            ("wFlags", f[..5].to_vec()),
            ("wMore", f[5..].to_vec()),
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
        for s in ELSEWHERE {
            assert_eq!(unlisted(s), Vec::<String>::new());
            assert!(captions(s).len() > 15);
        }
        let mut all = lines(STORY);
        all.extend(ELSEWHERE.iter().flat_map(|s| captions(s)));
        assert!(all.len() > 380, "only {} lines read", all.len());
        for l in CLAIMS.iter().map(|c| c.0).chain(PLAIN.iter().copied()) {
            let here = all.iter().any(|a| a == l) || STORY.contains(&format!(": words \"{l}\""));
            assert!(here, "nobody says {l}");
        }
        // Known bad: a new line without a decision.
        let more = format!("{STORY}\n    say \"You always\", \"ring twice.\"\n");
        assert_eq!(unlisted(&more), ["You always ring twice."]);
        let more = "SkyNew: db \"Quill lost the\", 10, \"Spoon.\", 0\n";
        assert_eq!(unlisted(more), ["Quill lost the Spoon."]);
    }
}
