//! Independent position oracle for the optional second walk.
use super::{A, Button, Down, Left, Right, Up, Walk};

pub(super) type Point = (u8, u8);
pub(super) const FRAMES: usize = 1800;
const LIMIT: usize = 180;

// Origin, duration (little endian), move count, then one absolute frame and direction
// per move. Even a pause spanning the entire comparison needs no event.
fn encode(trace: &[Point]) -> Option<Vec<u8>> {
    let &(x, y) = trace.first()?;
    if trace.len() > FRAMES {
        return None;
    }
    let mut record = vec![x, y];
    record.extend((trace.len() as u16).to_le_bytes());
    record.push(0);
    for (index, pair) in trace.windows(2).enumerate() {
        let [(x, y), (u, v)] = [pair[0], pair[1]];
        let direction = match (i16::from(u) - i16::from(x), i16::from(v) - i16::from(y)) {
            (0, 0) => continue,
            (1, 0) => 0,
            (-1, 0) => 1,
            (0, 1) => 2,
            (0, -1) => 3,
            _ => return None, // reset or discontinuity
        };
        if record.len() + 2 > LIMIT {
            return None;
        }
        record[4] += 1;
        record.extend((((index + 1) as u16) << 2 | direction).to_le_bytes());
    }
    Some(record)
}

// Only called with a completed in-memory record from encode.
fn decode(record: &[u8]) -> Vec<Point> {
    let (mut x, mut y) = (record[0], record[1]);
    let mut samples = Vec::new();
    assert_eq!(record.len(), 5 + 2 * usize::from(record[4]));
    for &bytes in record[5..].as_chunks::<2>().0 {
        let event = u16::from_le_bytes(bytes);
        samples.resize(usize::from(event >> 2), (x, y));
        match event & 3 {
            0 => x += 1,
            1 => x -= 1,
            2 => y += 1,
            _ => y -= 1,
        }
    }
    samples.resize(
        usize::from(u16::from_le_bytes([record[2], record[3]])),
        (x, y),
    );
    samples
}

impl Walk {
    // Locate the actual sprite, including seated and horizontally flipped
    // poses, independently of the controller schedule and game state.
    pub(super) fn turtle(&self) -> Point {
        let mut found = None;
        for y in 9..=12 {
            for x in 2..=17 {
                let matches = [18, 19].into_iter().any(|tile| {
                    [0, 7].into_iter().any(|flip| {
                        (0..8).all(|row| {
                            let i = tile * 16 + row * 2;
                            (0..8).all(|col| {
                                let bit = (7 - col) ^ flip;
                                let shade =
                                    (self.tiles[i] >> bit & 1) + 2 * (self.tiles[i + 1] >> bit & 1);
                                shade == 0
                                    || self.screen.0[(8 * y + row) * 160 + 8 * x + col] == shade
                            })
                        })
                    })
                });
                if matches {
                    assert!(
                        found.replace((x as u8, y as u8)).is_none(),
                        "ambiguous turtle"
                    );
                }
            }
        }
        found.expect("no turtle in rendered frame")
    }
}

pub fn compare() {
    for (name, route) in [
        ("straight", vec![(Right, 15), (A, 1)]),
        ("bell", vec![(Right, 10), (A, 1), (Right, 5), (A, 1)]),
        (
            "reversals",
            vec![(Right, 8), (Left, 8), (Right, 15), (A, 1)],
        ),
        ("reeds", vec![(Right, 2), (Down, 3), (Right, 3)]),
    ] {
        let mut w = Walk::new();
        w.frames(18);
        let mut raw = Vec::with_capacity(FRAMES);
        raw.push(w.turtle());
        let sample = |w: &mut Walk, raw: &mut Vec<Point>| {
            w.frames(1);
            raw.push(w.turtle());
        };
        let mut inputs = vec![None; FRAMES];
        let mut tap = |w: &mut Walk, raw: &mut Vec<Point>, key: Button| {
            inputs[raw.len()] = Some(key);
            w.gb.press_button(key);
            sample(w, raw);
            w.gb.release_button(key);
            sample(w, raw);
        };
        for (key, count) in route {
            for _ in 0..count {
                tap(&mut w, &mut raw, key);
            }
        }
        if name == "reeds" {
            assert_eq!(raw.last(), Some(&(7, 12)));
            // The arrival tap already showed two frames on the reeds.
            for _ in 0..27 {
                sample(&mut w, &mut raw);
            }
            w.card("A LIGHT IN REEDS", "STAY A MOMENT");
            sample(&mut w, &mut raw);
            w.card("TWO ON THE BRIDGE", "WALK EAST TOGETHER");
            for _ in 0..890 {
                sample(&mut w, &mut raw);
            }
            for key in [Right, Right, Right, Up, Up, Up] {
                tap(&mut w, &mut raw, key);
            }
            for _ in 0..7 {
                tap(&mut w, &mut raw, Right);
            }
            tap(&mut w, &mut raw, A);
        }
        while raw.len() < FRAMES {
            sample(&mut w, &mut raw);
        }
        assert_eq!(raw[0], (2, 9));
        assert_eq!(raw[FRAMES - 1], (17, 9));
        match name {
            "reeds" => w.card("YOU WAITED FOR ME", "WE CAME HOME"),
            "bell" => w.card("THE BELL SWAYED", "THE LAKE ANSWERED"),
            _ => w.card("MOON ON WATER", "A LONG WAY HOME"),
        }
        let record = encode(&raw).expect("ordinary route overflow");
        assert_eq!(decode(&record), raw);
        super::second::compare(name, &inputs, &raw, record[4]);
        println!(
            "{name} matched {FRAMES} displayed positions in {} bytes",
            record.len()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_partial_movies() {
        let changes: Vec<_> = (0..89).map(|i| (2 + i % 2, 9)).collect();
        assert_eq!(encode(&changes[..88]).unwrap().len(), LIMIT - 1);
        assert_eq!(encode(&changes), None);
        assert_eq!(encode(&[(17, 9), (2, 9)]), None);
        assert_eq!(encode(&[]), None);
        assert_eq!(encode(&[(2, 9); FRAMES + 1]), None);
    }
    #[test]
    fn last_frame_after_a_long_wait() {
        let mut raw = [(2, 9); FRAMES];
        raw[FRAMES - 1] = (3, 9);
        let record = encode(&raw).unwrap();
        assert_eq!(record.len(), 7);
        assert_eq!(decode(&record), raw);
    }
}
