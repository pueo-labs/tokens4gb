//! Host-only DMG display diorama around an unchanged 160x144 native frame (#5).
use std::{collections::BTreeMap, fmt::Write, fs, path::Path};

const WIDTH: usize = 160;
const HEIGHT: usize = 144;
const HEADER: &[u8] = b"P6\n160 144\n255\n";

fn read_ppm(path: &Path) -> Vec<[u8; 3]> {
    let raw = fs::read(path).expect("run walk.sh or decode docs/frames/together.png first");
    let body = raw
        .strip_prefix(HEADER)
        .expect("unexpected PPM header for 160x144 DMG capture");
    assert_eq!(body.len(), WIDTH * HEIGHT * 3);
    body.as_chunks::<3>().0.to_vec()
}

fn pack_rgb(px: [u8; 3]) -> u32 {
    (u32::from(px[0]) << 16) | (u32::from(px[1]) << 8) | u32::from(px[2])
}

// Encode each scanline as integer pixel runs. All four views share this literal
// block, painted last outside every surround and glass layer.
fn display(pixels: &[[u8; 3]]) -> String {
    assert_eq!(pixels.len(), WIDTH * HEIGHT);
    let mut paths = BTreeMap::<u32, String>::new();
    for (y, row) in pixels.as_chunks::<WIDTH>().0.iter().enumerate() {
        let mut x = 0;
        for run in row.chunk_by(|a, b| a == b) {
            let n = run.len();
            write!(
                paths.entry(pack_rgb(run[0])).or_default(),
                "M{x} {y}h{n}v1H{x}Z"
            )
            .unwrap();
            x += n;
        }
    }
    let mut text = String::from("<g shape-rendering=\"crispEdges\">\n");
    for (color, path) in paths {
        writeln!(text, "<path fill=\"#{color:06x}\" d=\"{path}\"/>").unwrap();
    }
    text.push_str("</g>");
    text
}

fn surround(view: i32) -> String {
    let rear = 4 * view;
    let rim = -2 * view;
    let shine = 8 * view;
    format!(
        r##"<defs>
<linearGradient id="dusk" x2="0" y2="1"><stop stop-color="#172434"/><stop offset="1" stop-color="#2b4252"/></linearGradient>
<linearGradient id="shell" x2="0" y2="1"><stop stop-color="#dad7cc"/><stop offset=".12" stop-color="#c9c6ba"/><stop offset="1" stop-color="#a7a498"/></linearGradient>
<linearGradient id="lens" x2="0" y2="1"><stop stop-color="#5d626e"/><stop offset="1" stop-color="#41454f"/></linearGradient>
</defs>
<rect width="256" height="216" fill="url(#dusk)"/>
<g transform="translate({rear} 0)" fill="none" stroke="#a2c19a" stroke-opacity=".22">
<path d="M-8 26Q44 12 96 22T204 18T264 24 M-8 198Q48 186 108 194T210 190T264 196"/>
<path d="M18 196v-26M24 196v-18M236 196v-24M242 196v-15" stroke-width="1.5"/>
</g>
<g transform="translate({rim} 0)">
<rect x="20" y="10" width="216" height="200" rx="14" fill="#0e1722"/>
<rect x="20" y="6" width="216" height="198" rx="14" fill="url(#shell)" stroke="#ebe8de"/>
<path d="M22 20h212M40 6v14M216 6v14" stroke="#969387" stroke-width="1"/>
<rect x="30" y="24" width="196" height="168" rx="9" fill="url(#lens)" stroke="#2c2f37" stroke-width="1.5"/>
<rect x="44" y="32" width="168" height="152" rx="3" fill="#222a2a" stroke="#181e1e" stroke-width="1.5"/>
<line x1="44" y1="29" x2="96" y2="29" stroke="#7c2850" stroke-width="1.5"/>
<line x1="160" y1="29" x2="212" y2="29" stroke="#2c3a74" stroke-width="1.5"/>
<circle cx="37" cy="74" r="3" fill="#2c1218"/><circle cx="37" cy="74" r="1.8" fill="#d94b43"/>
<rect x="34" y="196" width="16" height="3" rx="1.5" fill="#7d7a70"/>
<rect x="206" y="196" width="16" height="3" rx="1.5" fill="#7d7a70"/>
</g>
<path transform="translate({shine} 0)" d="M56 26h28l-4 4H52ZM176 186h30l-3 3h-30Z" fill="#ecf2c9" opacity=".28"/>
"##
    )
}

fn svg(screen: &str, view: Option<i32>) -> String {
    let (w, h, x, y, title, frame) = match view {
        Some(direction) => (
            256,
            216,
            48,
            36,
            "Walk Home, host showcase",
            surround(direction),
        ),
        None => (WIDTH, HEIGHT, 0, 0, "Walk Home, DMG replay", String::new()),
    };
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{}" height="{}" viewBox="0 0 {w} {h}">
<title>{title}</title>
{frame}<g transform="translate({x} {y})">
{screen}
</g>
</svg>
"#,
        w * 3,
        h * 3
    )
}

// Read back the crisp-edge run vocabulary independently of the encoder.
// Every pixel must be covered exactly once with no gaps or overlaps.
fn read_screen(screen: &str) -> Vec<[u8; 3]> {
    let mut pixels = vec![None; WIDTH * HEIGHT];
    for path in screen.lines().filter(|s| s.starts_with("<path ")) {
        let (fill, data) = path
            .strip_prefix("<path fill=\"#")
            .unwrap()
            .split_once("\" d=\"")
            .unwrap();
        let color = u32::from_str_radix(fill, 16).unwrap();
        let rgb = [
            ((color >> 16) & 0xff) as u8,
            ((color >> 8) & 0xff) as u8,
            (color & 0xff) as u8,
        ];
        for rect in data.strip_suffix("\"/>").unwrap().split_terminator('Z') {
            let (x, tail) = rect.strip_prefix('M').unwrap().split_once(' ').unwrap();
            let (y, tail) = tail.split_once('h').unwrap();
            let (width, end) = tail.split_once("v1H").unwrap();
            assert_eq!(x, end);
            let x: usize = x.parse().unwrap();
            let y: usize = y.parse().unwrap();
            let width: usize = width.parse().unwrap();
            assert!(width > 0 && x + width <= WIDTH && y < HEIGHT);
            for slot in &mut pixels[WIDTH * y + x..WIDTH * y + x + width] {
                assert!(slot.is_none(), "overlapping pixel at {x},{y}");
                *slot = Some(rgb);
            }
        }
    }
    pixels
        .into_iter()
        .map(|slot| slot.expect("uncovered pixel in screen SVG"))
        .collect()
}

#[test]
fn compare_views() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let pixels = read_ppm(&root.join("target/together.ppm"));
    let screen = display(&pixels);
    assert_eq!(read_screen(&screen), pixels);
    let mut altered = pixels.clone();
    altered[0][0] ^= 1;
    assert_ne!(read_screen(&display(&altered)), pixels);

    let dir = root.join("docs/showcase");
    let refresh = std::env::var("DMG_SHOWCASE_REFRESH").as_deref() == Ok("1");
    if refresh {
        fs::create_dir_all(&dir).unwrap();
    }
    let mut views = Vec::new();
    for (name, view) in [
        ("native", None),
        ("fixed", Some(0)),
        ("left", Some(-1)),
        ("right", Some(1)),
    ] {
        let text = svg(&screen, view);
        assert!(text.ends_with(&format!("{screen}\n</g>\n</svg>\n")));
        assert!(!views.contains(&text));
        let file = dir.join(format!("{name}.svg"));
        if refresh {
            fs::write(&file, &text).unwrap();
        }
        assert_eq!(
            fs::read_to_string(&file).unwrap().replace("\r\n", "\n"),
            text
        );
        views.push(text);
    }
}
