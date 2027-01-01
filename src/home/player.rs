//! A player made of button presses. It looks at work RAM to decide when to
//! press, and never writes anything: every step is a held pad for one frame.
use crate::libretro::Console;
use std::{collections::HashMap, path::Path};

pub struct Symbols(HashMap<String, usize>);

impl Symbols {
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Self(
            text.lines()
                .filter_map(|l| {
                    let (at, name) = l.split_once(' ')?;
                    let addr = usize::from_str_radix(at.split_once(':')?.1, 16).ok()?;
                    Some((name.to_string(), addr))
                })
                .collect(),
        ))
    }
    pub fn at(&self, name: &str) -> usize {
        *self.0.get(name).unwrap_or_else(|| panic!("no symbol {name}"))
    }
}

pub struct Player<'a> {
    pub c: Console,
    pub s: &'a Symbols,
    /// Every button state given so far, as (buttons, frames).
    pub tape: Vec<(u16, u32)>,
    pub shots: Option<std::path::PathBuf>,
}

impl<'a> Player<'a> {
    pub fn new(c: Console, s: &'a Symbols) -> Self {
        Self {
            c,
            s,
            tape: vec![],
            shots: None,
        }
    }
    pub fn byte(&self, name: &str) -> u8 {
        self.c.work()[self.s.at(name) - 0xc000]
    }
    pub fn word(&self, name: &str) -> u16 {
        let i = self.s.at(name) - 0xc000;
        u16::from_le_bytes([self.c.work()[i], self.c.work()[i + 1]])
    }
    pub fn bytes(&self, name: &str, n: usize) -> Vec<u8> {
        let i = self.s.at(name) - 0xc000;
        self.c.work()[i..i + n].to_vec()
    }
    pub fn hold(&mut self, buttons: u16, frames: u32) {
        for _ in 0..frames {
            self.c.step(buttons);
            match self.tape.last_mut() {
                Some(t) if t.0 == buttons => t.1 += 1,
                _ => self.tape.push((buttons, 1)),
            }
        }
    }
    pub fn tap(&mut self, buttons: u16) {
        self.hold(buttons, 4);
        self.hold(0, 6);
    }
    /// Wait without pressing until `done`, or fail after `limit` frames.
    pub fn until(&mut self, limit: u32, what: &str, done: impl Fn(&Self) -> bool) {
        for _ in 0..limit {
            if done(self) {
                return;
            }
            self.hold(0, 1);
        }
        self.shot("stuck");
        panic!("waited {limit} frames for {what}, place {} x {}", self.byte("wScene"), self.word("wX"));
    }
    pub fn shot(&mut self, name: &str) {
        if let Some(d) = &self.shots {
            std::fs::create_dir_all(d).unwrap();
            std::fs::write(d.join(format!("{name}.ppm")), self.c.ppm()).unwrap();
        }
    }
}
