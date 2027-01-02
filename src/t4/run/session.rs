//! One project with its image, its names and its routes, ready to be played.
//! `run` plays one route and keeps everything. `test` plays them all.

use super::super::build::{record, rom};
use super::super::shelf::hash::sha256;
use super::super::shelf::host::Error;
use super::super::shelf::json::{Value, object};
use super::super::shelf::lines::quoted;
use super::super::shelf::paths::Scratch;
use super::super::shelf::png::{self, Image};
use super::super::shelf::report::{Evidence, Exit, Finding, Level};
use super::super::shelf::route::{self, Action, Fill, Route, Step};
use super::super::shelf::wav::Sound;
use super::core::{self, Core, Phase};
use super::game::{self, Game, Place as Home, Stop, advice, broken_line};
use super::names::{Names, Place};
use super::play::{self, Machine, Played, Script, seconds};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Where `expect picture NAME` looks.
const PICTURES: &str = "tests/pictures";
const ROUTES: &str = "tests";
/// The longest route, one hour. A longer one is a slip of the finger.
const MAX_FRAMES: u64 = 216_000;
/// A play without a route: five seconds without a press.
const IDLE: u32 = 300;
/// Frames a game may take to read its save after the power comes on.
const WAKE: u32 = 180;

pub struct Session {
    pub home: Home,
    pub game: Game,
    /// ` --image FILE` when it is not the one the project names.
    image_words: String,
    image: String,
    path: PathBuf,
    names: Names,
}

/// A route that has been read and whose names all mean something.
pub struct RouteFile {
    /// Its path, or `None` for a play without a route.
    pub file: Option<String>,
    pub name: String,
    pub route: Route,
    places: BTreeMap<String, Place>,
    pub pictures: BTreeMap<String, Image>,
    /// Pictures the route expects that nobody has stored.
    pub missing: Vec<(usize, String)>,
    /// What is odd about the file, though it can be played.
    pub remarks: Vec<Finding>,
}

/// What is left of a play.
pub struct Outcome {
    pub who: String,
    pub fill: Fill,
    pub rate: f64,
    pub played: Played,
    pub warnings: Vec<Finding>,
    pub sound: Sound,
    /// The last picture, on a slow screen without a light.
    pub pocket: Option<Image>,
    pub battery: Option<Vec<u8>>,
    /// What came back after the power was off, such as `best 120`.
    pub kept: Vec<String>,
    pub values: Vec<(String, i64)>,
}

impl Session {
    pub fn open(command: &str, home: Home, image: Option<String>) -> Result<Self, Stop> {
        let stop = |exit, text: String| game::stopped(command, exit, text);
        let game = Game::open(command, &home.project)?;
        let named = image.is_some();
        let image_words = image
            .as_ref()
            .map_or(String::new(), |image| format!(" --image {}", quoted(image)));
        let image = image.unwrap_or_else(|| game.image.clone());
        let path = home
            .project
            .path(&image)
            .map_err(|problem| stop(Exit::Usage, problem))?;
        if !path.is_file() {
            let text = if named {
                format!("there is no file {image} in this project")
            } else {
                format!(
                    "there is no game at {image}. Build it first: cargo t4 build{}",
                    home.suffix
                )
            };
            return Err(stop(Exit::Usage, text));
        }
        let bytes = home
            .project
            .read(&image)
            .map_err(|problem| stop(Exit::Broke, problem))?;
        if let Err(problem) = rom::inspect(&bytes) {
            return Err(stop(
                Exit::Broke,
                format!("{image} is not a whole Game Boy image: {problem}"),
            ));
        }
        let names = Names::load(&home.project, &game, &image)
            .map_err(|finding| game::one_finding(command, *finding))?;
        Ok(Self {
            home,
            game,
            image_words,
            image,
            path,
            names,
        })
    }

    /// Say when the game is older than the files it is made from. An image
    /// that was asked for by name may be an old one on purpose.
    pub fn old_build(&self, level: Level) -> record::Verdict {
        if !self.image_words.is_empty() {
            let text = format!(
                "whether {} was built from the files as they are now",
                self.image
            );
            return record::Verdict::NotChecked(text);
        }
        record::look(&self.home.project, &self.game, &self.home.suffix, level)
    }

    /// Every route of the project: those in `game.t4`, then the rest in `tests/`.
    pub fn routes(&self) -> Result<Vec<String>, String> {
        let mut routes = self.game.routes.clone();
        let folder = self.home.project.path(ROUTES)?;
        if folder.is_dir() {
            let problem = |e: std::io::Error| format!("cannot look into {ROUTES}: {e}");
            let mut found = Vec::new();
            for entry in std::fs::read_dir(folder).map_err(problem)? {
                let name = entry.map_err(problem)?.file_name();
                if let Some(name) = name.to_str().filter(|name| name.ends_with(".route")) {
                    found.push(format!("{ROUTES}/{name}"));
                }
            }
            found.sort();
            routes.extend(found);
        }
        let mut seen = std::collections::BTreeSet::new();
        routes.retain(|route| seen.insert(route.clone()));
        Ok(routes)
    }

    /// Read a route, its names and its pictures. Everything that can be wrong
    /// with the file is found here, before anything is played.
    pub fn read_route(&self, file: &str) -> Result<RouteFile, Box<Finding>> {
        let broken = |line, text: String| {
            Box::new(Finding {
                rule: "t4.line".into(),
                title: text,
                file: Some(file.into()),
                line,
                ..Finding::default()
            })
        };
        let text = self
            .home
            .project
            .read_text(file)
            .map_err(|problem| broken(None, problem))?;
        let route =
            route::parse(file, &text, &core::INPUTS).map_err(|p| Box::new(broken_line(p)))?;
        let mut places = BTreeMap::new();
        let mut pictures = BTreeMap::new();
        let mut missing = Vec::new();
        let mut remarks: Vec<Finding> = Vec::new();
        let mut frames = 0u64;
        for Step { line, action } in &route.steps {
            let broken = |text| broken(Some(*line), text);
            frames += match action {
                Action::Wait(frames) => u64::from(*frames),
                Action::Tap { frames, .. } => 2 * u64::from(*frames),
                Action::Hold { frames, .. } => u64::from(*frames),
                Action::Until { within, .. } | Action::FirstChange { within, .. } => {
                    u64::from(*within)
                }
                _ => 0,
            };
            match action {
                Action::Tap { inputs, .. }
                | Action::Hold { inputs, .. }
                | Action::FirstChange { inputs, .. } => {
                    core::check_inputs(inputs).map_err(broken)?
                }
                Action::Until { check, .. } | Action::Expect(check) => {
                    let place = self.names.find(&check.name).map_err(broken)?;
                    if let (Some(address), Place::Frame) = (self.names.frame, place)
                        && !places.contains_key(&check.name)
                    {
                        remarks.push(two_meanings(file, *line, address));
                    }
                    places.insert(check.name.clone(), place);
                }
                Action::ExpectPicture(name) => match self.stored(name).map_err(broken)? {
                    Some(image) => {
                        pictures.insert(name.clone(), image);
                    }
                    None => missing.push((*line, name.clone())),
                },
                Action::Move { .. } => {
                    return Err(broken("this machine has no mouse to move".into()));
                }
                Action::Wait(_) | Action::Shot(_) => {}
            }
        }
        if frames > MAX_FRAMES {
            return Err(broken(
                None,
                format!("this route can take {frames} frames. The limit is {MAX_FRAMES}, one hour"),
            ));
        }
        let name = file
            .strip_suffix(".route")
            .unwrap_or(file)
            .strip_prefix("tests/")
            .unwrap_or(file)
            .replace('/', "-");
        Ok(RouteFile {
            file: Some(file.into()),
            name,
            route,
            places,
            pictures,
            missing,
            remarks,
        })
    }

    /// A play without a route: switch on and watch.
    pub fn no_route(until: Option<u64>) -> RouteFile {
        let frames = until.map_or(IDLE, |until| until.clamp(1, MAX_FRAMES) as u32);
        let action = Action::Wait(frames);
        RouteFile {
            file: None,
            name: "no-route".into(),
            route: Route {
                memory: Fill::Zeros,
                steps: vec![Step { line: 0, action }],
            },
            places: BTreeMap::new(),
            pictures: BTreeMap::new(),
            missing: Vec::new(),
            remarks: Vec::new(),
        }
    }

    pub fn stored_name(name: &str) -> String {
        format!("{PICTURES}/{name}.png")
    }

    fn stored(&self, name: &str) -> Result<Option<Image>, String> {
        let file = Self::stored_name(name);
        if !self.home.project.path(&file)?.exists() {
            return Ok(None);
        }
        let image = png::read(&self.home.project.read(&file)?);
        image
            .map(Some)
            .map_err(|problem| format!("{file}: {problem}"))
    }

    /// The command that plays this route again.
    pub fn again(&self, route: &RouteFile) -> String {
        let route = route
            .file
            .as_ref()
            .map_or(String::new(), |file| format!(" --route {}", quoted(file)));
        format!(
            "cargo t4 run{route}{}{}",
            self.image_words, self.home.suffix
        )
    }

    /// Play `route` in the emulator `name`. `Error::Missing` means that it is
    /// not installed, which is never a pass.
    pub fn play(
        &self,
        route: &RouteFile,
        name: &str,
        fill: Fill,
        until: Option<u64>,
    ) -> Result<Outcome, Error> {
        let mut best: Option<Outcome> = None;
        for &phase in core::phases(name) {
            let out = self.play_once(route, name, fill, until, phase)?;
            if out.passed() {
                return Ok(out);
            }
            let score = |out: &Outcome| (out.played.passed, out.played.frames);
            if best.as_ref().is_none_or(|best| score(&out) > score(best)) {
                best = Some(out);
            }
        }
        best.ok_or_else(|| Error::Failed(format!("nobody knows how to start {name}")))
    }

    fn play_once(
        &self,
        route: &RouteFile,
        name: &str,
        fill: Fill,
        until: Option<u64>,
        phase: Phase,
    ) -> Result<Outcome, Error> {
        let again = self.again(route);
        let answers = self.answers(route, name, fill, phase)?;
        let script = Script {
            route: &route.route,
            file: route.file.as_deref(),
            places: &route.places,
            pictures: &route.pictures,
            answers: &answers,
            until,
            again: &again,
        };
        let folder = Scratch::new().map_err(Error::Failed)?;
        let mut machine = Core::start(name, &self.path, folder.path(), fill, phase, None)?;
        let played = play::play(&mut machine, &script);
        let battery = machine.save().filter(|save| !save.is_empty());
        let mut out = Outcome {
            who: machine.version().to_string(),
            fill,
            rate: machine.rate(),
            warnings: machine.oddities(script.file, &again),
            values: self.values(&machine),
            sound: machine.sound(),
            pocket: machine.pocket(),
            battery,
            kept: Vec::new(),
            played,
        };
        drop(machine);
        // What the player earned has to be there tomorrow.
        if until.is_none()
            && out.passed()
            && !self.game.board.keep.is_empty()
            && name == core::STRICT
        {
            self.power_off(route, name, phase, &mut out)?;
        }
        Ok(out)
    }

    /// Switch off and on again after a route, and see that the values the
    /// project wants to keep come back.
    fn power_off(
        &self,
        route: &RouteFile,
        name: &str,
        phase: Phase,
        out: &mut Outcome,
    ) -> Result<(), Error> {
        let Some(battery) = &out.battery else {
            return Ok(());
        };
        let folder = Scratch::new().map_err(Error::Failed)?;
        // Working memory has forgotten everything by then.
        let fill = super::other_fill(out.fill);
        let mut machine = Core::start(name, &self.path, folder.path(), fill, phase, Some(battery))?;
        let wanted: Vec<(&String, i64)> = self
            .game
            .board
            .keep
            .iter()
            .filter_map(|(name, _)| {
                let (_, value) = out.values.iter().find(|(own, _)| own == name)?;
                Some((name, *value))
            })
            .collect();
        let mut left: Vec<&(&String, i64)> = wanted.iter().collect();
        for _ in 0..WAKE {
            machine.step(&[]).map_err(Error::Failed)?;
            let now = self.values(&machine);
            left.retain(|(name, value)| !now.iter().any(|(own, v)| own == *name && v == value));
            if left.is_empty() {
                break;
            }
        }
        for (name, value) in &wanted {
            out.played.checks += 1;
            if !left.iter().any(|(lost, _)| lost == name) {
                out.played.passed += 1;
                out.kept.push(format!("{name} {value}"));
            }
        }
        let now = self.values(&machine);
        for (name, value) in left {
            let found = now.iter().find(|(own, _)| own == *name);
            out.played.findings.push(Finding {
                rule: "gb.save-lost".into(),
                title: format!("{name} is forgotten when the power goes off"),
                file: Some(game::FILE.into()),
                line: self.game.board.keep.iter().find(|(own, _)| own == *name).map(|(_, l)| *l),
                found: Some(format!(
                    "{} after switching on again",
                    found.map_or("nothing".into(), |(_, v)| v.to_string())
                )),
                limit: Some(format!("{value}, as at the end of {}", route.name)),
                evidence: Some(Evidence::Measured(core::title(core::STRICT).into())),
                why: Some(format!(
                    "The player switches off and loses it. The game had {WAKE} frames to read it back."
                )),
                fixes: vec![
                    advice("Write it to the save memory at $A000 when it changes. Open that memory with $0A at $0000 first, and close it again."),
                    advice("Read it back when the game starts, before the title."),
                ],
                again: Some(self.again(route)),
                ..Finding::default()
            });
        }
        Ok(())
    }

    /// For each `first-change`, after how many frames the screen differs from
    /// the same game without the press. Both are played from the start.
    fn answers(
        &self,
        route: &RouteFile,
        name: &str,
        fill: Fill,
        phase: Phase,
    ) -> Result<BTreeMap<usize, Option<u32>>, Error> {
        let mut answers = BTreeMap::new();
        let mut before: Vec<Step> = Vec::new();
        for step in &route.route.steps {
            let Action::FirstChange { inputs, within } = &step.action else {
                before.push(step.clone());
                continue;
            };
            let mut pictures = [&[][..], inputs].map(|inputs| {
                let mut steps = before.clone();
                for _ in 0..*within {
                    for action in [
                        match inputs {
                            [] => Action::Wait(1),
                            inputs => Action::Hold {
                                inputs: inputs.to_vec(),
                                frames: 1,
                            },
                        },
                        Action::Shot(String::new()),
                    ] {
                        steps.push(Step { line: 0, action });
                    }
                }
                self.last_shots(route, steps, name, (fill, phase), *within as usize)
            });
            let pressed = std::mem::replace(&mut pictures[1], Ok(Vec::new()))?;
            let idle = std::mem::replace(&mut pictures[0], Ok(Vec::new()))?;
            let first = idle.iter().zip(&pressed).position(|(a, b)| a != b);
            let answer = first.map(|at| at as u32 + 1);
            answers.insert(step.line, answer);
            before.push(Step {
                line: step.line,
                action: Action::Hold {
                    inputs: inputs.clone(),
                    frames: answer.unwrap_or(*within),
                },
            });
        }
        Ok(answers)
    }

    /// Play `steps` and give back what its last `count` pictures were.
    fn last_shots(
        &self,
        route: &RouteFile,
        steps: Vec<Step>,
        name: &str,
        (fill, phase): (Fill, Phase),
        count: usize,
    ) -> Result<Vec<[u8; 32]>, Error> {
        let script = Script {
            route: &Route {
                memory: fill,
                steps,
            },
            file: None,
            places: &route.places,
            pictures: &route.pictures,
            answers: &BTreeMap::new(),
            until: None,
            again: "",
        };
        let folder = Scratch::new().map_err(Error::Failed)?;
        let mut machine = Core::start(name, &self.path, folder.path(), fill, phase, None)?;
        let played = play::play(&mut machine, &script);
        let from = played.shots.len().saturating_sub(count);
        let shots = played.shots[from..].iter();
        Ok(shots
            .map(|(_, image)| sha256(image.colors().as_flattened()))
            .collect())
    }

    /// The values that `game.t4` names, as they are now.
    fn values(&self, machine: &dyn Machine) -> Vec<(String, i64)> {
        let named = self.game.values.iter();
        named
            .filter_map(|value| {
                let place = self.names.find(&value.name).ok()?;
                Some((value.name.clone(), machine.read(place)?))
            })
            .collect()
    }

    /// What to say about a picture that a route expects and nobody stored.
    pub fn missing_picture(
        &self,
        route: &RouteFile,
        line: usize,
        name: &str,
        seen: &str,
    ) -> Finding {
        Finding {
            rule: "route.no-picture".into(),
            title: format!("Nobody has stored the picture {name} yet"),
            file: route.file.clone(),
            line: Some(line),
            fixes: vec![advice(format!(
                "Look at {seen}. If it is what you want, store it: {} --accept",
                self.again(route)
            ))],
            ..Finding::default()
        }
    }
}

/// A name that means one thing in a route and another in the game.
fn two_meanings(file: &str, line: usize, address: u16) -> Finding {
    Finding {
        rule: "route.two-meanings".into(),
        level: Level::Warning,
        title: "frame in a route is the number of pictures since the game began, not the frame of your game".into(),
        file: Some(file.into()),
        line: Some(line),
        fixes: vec![advice(format!(
            "To look at your own, give it another name in {}, such as: value my-frame ${address:04X}",
            game::FILE
        ))],
        ..Finding::default()
    }
}

impl Outcome {
    pub fn passed(&self) -> bool {
        self.played.finished && self.played.findings.is_empty()
    }

    /// `20.0 s, 1202 frames`
    pub fn length(&self) -> String {
        let frames = self.played.frames;
        format!("{}, {frames} frames", seconds(frames, self.rate))
    }

    pub fn checks(&self) -> String {
        match (self.played.passed, self.played.checks) {
            (0, 0) => "no checks".into(),
            (passed, 1) => format!("{passed} of 1 check passed"),
            (passed, all) => format!("{passed} of {all} checks passed"),
        }
    }

    pub fn story(&self) -> Vec<String> {
        let events = self.played.events.iter();
        events
            .map(|event| {
                let time = seconds(event.frame, self.rate);
                format!("  {time:>8}  frame {:<6} {}", event.frame, event.text)
            })
            .collect()
    }

    pub fn json(&self, files: &[String]) -> Value {
        let events = self.played.events.iter().map(|event| {
            object([
                ("frame", (event.frame as f64).into()),
                ("text", event.text.clone().into()),
            ])
        });
        let values = self
            .values
            .iter()
            .map(|(name, value)| (name.clone(), (*value as f64).into()));
        object([
            ("emulator", self.who.clone().into()),
            ("memory", fill_words(self.fill).into()),
            ("frames", (self.played.frames as f64).into()),
            ("frame_rate", self.rate.into()),
            ("finished", self.played.finished.into()),
            ("checks", self.played.checks.into()),
            ("passed", self.played.passed.into()),
            ("skipped", self.played.skipped.clone().into()),
            ("kept", self.kept.clone().into()),
            ("events", Value::List(events.collect())),
            ("values", Value::Object(values.collect())),
            ("files", files.to_vec().into()),
        ])
    }
}

pub fn fill_words(fill: Fill) -> String {
    match fill {
        Fill::Zeros => "zeros".into(),
        Fill::Ones => "ones".into(),
        Fill::Random(seed) => format!("noise {seed}"),
    }
}

/// When there was something to hear, in seconds from the start. The click of
/// the power switch, in the first tenth of a second, does not count.
pub fn heard(sound: &Sound) -> Option<(f64, f64)> {
    let click = (sound.rate / 10 * u32::from(sound.channels)) as usize;
    let loud = |sample: &i16| sample.unsigned_abs() > 200;
    let first = click + sound.samples.iter().skip(click).position(loud)?;
    let last = sound.samples.iter().rposition(loud)?;
    let time = |at: usize| at as f64 / f64::from(sound.channels) / f64::from(sound.rate);
    Some((time(first), time(last)))
}

/// Read the words every playing verb shares: the project, and whether there is
/// to be a second opinion.
pub fn common(command: &str, args: &mut Vec<String>) -> Result<(Session, bool), Stop> {
    let usage = |problem| game::stopped(command, Exit::Usage, problem);
    let core = game::option(args, "--core", "an emulator's name").map_err(usage)?;
    let image = game::option(args, "--image", "a file").map_err(usage)?;
    let home = game::place(args).map_err(usage)?;
    let second = match core.as_deref() {
        None | Some(core::SECOND) => true,
        Some("none" | core::STRICT) => false,
        Some(core) => {
            return Err(usage(format!(
                "SameBoy always plays, and --core says who gives a second opinion: gambatte, or none. Not {core:?}"
            )));
        }
    };
    Ok((Session::open(command, home, image)?, second))
}
