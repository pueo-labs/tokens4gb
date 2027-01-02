//! A guess at the screen of the first Game Boy, without a light: greenish, weak
//! in contrast, with gaps between its dots, and so slow that what has moved
//! is still there for a moment.

use super::run::core::GREYS;
use super::shelf::png::{Color, Image, Pixels};

/// Dots on the side of each pixel.
const TIMES: usize = 4;
/// From light to dark, as they look by daylight.
const INK: [[i32; 3]; 4] = [
    [186, 192, 138],
    [148, 158, 108],
    [98, 112, 80],
    [58, 72, 58],
];
/// How much of a picture is still there after one, two and three more.
const LEFT: [i32; 4] = [100, 45, 20, 8];

/// The last of `pictures` as that screen shows it, with a trace of those before.
/// They are in greys, all of one size, and the newest comes last.
pub fn screen(pictures: &[Image]) -> Option<Image> {
    let last = pictures.last()?;
    let (width, height) = (last.width, last.height);
    let fits = |image: &&Image| (image.width, image.height) == (width, height);
    let layers: Vec<(i32, Vec<Color>)> = pictures
        .iter()
        .rev()
        .filter(fits)
        .zip(LEFT)
        .map(|(image, part)| (part, image.colors()))
        .collect();
    let all: i32 = layers.iter().map(|(part, _)| part).sum();
    let dots: Vec<[i32; 3]> = (0..width * height)
        .map(|at| {
            std::array::from_fn(|channel| {
                let parts = layers
                    .iter()
                    .map(|(part, colors)| part * ink(colors[at])[channel]);
                parts.sum::<i32>() / all
            })
        })
        .collect();
    let mut out = vec![[0; 4]; width * height * TIMES * TIMES];
    for (i, pixel) in out.iter_mut().enumerate() {
        let (x, y) = (i % (width * TIMES), i / (width * TIMES));
        let own = dots[y / TIMES * width + x / TIMES];
        // The gap between two dots lets the background through.
        let gap = x % TIMES == TIMES - 1 || y % TIMES == TIMES - 1;
        let mix = |channel: usize| match gap {
            true => (own[channel] * 2 + INK[0][channel]) / 3,
            false => own[channel],
        };
        *pixel = [mix(0) as u8, mix(1) as u8, mix(2) as u8, 255];
    }
    Some(Image {
        width: width * TIMES,
        height: height * TIMES,
        pixels: Pixels::Direct(out),
    })
}

fn ink([_, green, _, alpha]: Color) -> [i32; 3] {
    let shade = GREYS.iter().position(|grey| *grey == green);
    INK[shade.filter(|_| alpha > 0).unwrap_or(0)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_has_moved_leaves_a_trace() {
        let dot = |at: usize| {
            let mut colors = vec![[255, 255, 255, 255]; 2];
            colors[at] = [0, 0, 0, 255];
            Image {
                width: 2,
                height: 1,
                pixels: Pixels::Direct(colors),
            }
        };
        let still = screen(&[dot(0), dot(0)]).unwrap();
        let moved = screen(&[dot(1), dot(0)]).unwrap();
        assert_eq!((still.width, still.height), (8, 4));
        // The dot is darkest where it is, and its old place is not yet clean.
        assert!(moved.color(0, 0)[1] < moved.color(4, 0)[1]);
        assert!(moved.color(4, 0)[1] < still.color(4, 0)[1]);
        // Gaps are lighter than the dot itself.
        assert!(still.color(3, 0)[1] > still.color(0, 0)[1]);
        assert!(screen(&[]).is_none());
    }
}
