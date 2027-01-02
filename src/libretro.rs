//! A small libretro front end, standard library only, for driving an unchanged
//! cartridge image in a full emulator core with a controller and nothing else.
//!
//! Cores keep global state, so one console exists at a time in a process.
use std::{
    collections::HashMap,
    ffi::{CStr, CString, c_char, c_void},
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, PoisonError},
};

#[cfg(target_os = "linux")]
unsafe extern "C" {
    fn dlopen(file: *const c_char, flags: i32) -> *mut c_void;
    fn dlsym(handle: *mut c_void, name: *const c_char) -> *mut c_void;
    fn dlclose(handle: *mut c_void) -> i32;
}

#[repr(C)]
struct Game {
    path: *const c_char,
    data: *const c_void,
    size: usize,
    meta: *const c_char,
}
#[repr(C)]
struct Variable {
    key: *const c_char,
    value: *const c_char,
}

#[repr(C)]
struct Region {
    flags: u64,
    data: *const u8,
    offset: usize,
    start: usize,
    select: usize,
    disconnect: usize,
    len: usize,
    space: *const c_char,
}
#[repr(C)]
struct Map {
    list: *const Region,
    count: u32,
}

#[derive(Default)]
struct State {
    /// Address, host pointer and length of each region the core shows.
    map: Vec<(usize, usize, usize)>,
    format: u32,
    width: usize,
    height: usize,
    pitch: usize,
    raw: Vec<u8>,
    audio: Vec<i16>,
    options: HashMap<String, CString>,
    forced: HashMap<String, CString>,
    pad: u16,
    dir: CString,
}

static OWNER: Mutex<()> = Mutex::new(());
static STATE: Mutex<Option<State>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    let mut s = STATE.lock().unwrap_or_else(PoisonError::into_inner);
    f(s.get_or_insert_with(State::default))
}

extern "C" fn log(_level: u32, _text: *const c_char) {}

extern "C" fn environment(cmd: u32, data: *mut c_void) -> bool {
    // SAFETY: each arm reads or writes the type the libretro API gives for it.
    unsafe {
        match cmd & 0xffff {
            10 => with(|s| s.format = *(data as *const u32)),
            9 | 30 | 31 => with(|s| *(data as *mut *const c_char) = s.dir.as_ptr()),
            3 => *(data as *mut bool) = true,
            17 => *(data as *mut bool) = false,
            27 => *(data as *mut extern "C" fn(u32, *const c_char)) = log,
            16 => {
                let mut p = data as *const Variable;
                while !(*p).key.is_null() {
                    let key = CStr::from_ptr((*p).key).to_string_lossy().into_owned();
                    let text = CStr::from_ptr((*p).value).to_string_lossy();
                    let first = text.split_once("; ").map_or("", |t| t.1).split('|').next();
                    let value = CString::new(first.unwrap_or("")).unwrap();
                    with(|s| s.options.insert(key, value));
                    p = p.add(1);
                }
            }
            15 => {
                let v = &mut *(data as *mut Variable);
                if v.key.is_null() {
                    return false;
                }
                let key = CStr::from_ptr(v.key).to_string_lossy().into_owned();
                let found = with(|s| {
                    let o = s.forced.get(&key).or_else(|| s.options.get(&key));
                    o.map(|o| o.as_ptr())
                });
                v.value = found.unwrap_or(std::ptr::null());
                return found.is_some();
            }
            36 => {
                let m = &*(data as *const Map);
                let list = std::slice::from_raw_parts(m.list, m.count as usize);
                let map = list.iter().filter(|r| !r.data.is_null());
                let map = map.map(|r| (r.start, r.data.add(r.offset) as usize, r.len));
                let map = map.collect();
                with(|s| s.map = map);
            }
            _ => return false,
        }
    }
    true
}

extern "C" fn video(data: *const c_void, w: u32, h: u32, pitch: usize) {
    if data.is_null() {
        return;
    }
    // SAFETY: the core owns `pitch * h` bytes for this call. Decoding waits
    // until somebody looks at the picture.
    let raw = unsafe { std::slice::from_raw_parts(data as *const u8, pitch * h as usize) };
    with(|s| {
        (s.width, s.height, s.pitch) = (w as usize, h as usize, pitch);
        s.raw.clear();
        s.raw.extend_from_slice(raw);
    });
}

impl State {
    fn rgb(&self, x: usize, y: usize) -> [u32; 3] {
        let row = &self.raw[y * self.pitch..];
        if self.format == 1 {
            let p = &row[x * 4..x * 4 + 4];
            return [p[2] as u32, p[1] as u32, p[0] as u32];
        }
        let v = u16::from_le_bytes([row[x * 2], row[x * 2 + 1]]) as u32;
        if self.format == 2 {
            [v >> 11 << 3, (v >> 5 & 63) << 2, (v & 31) << 3]
        } else {
            [(v >> 10 & 31) << 3, (v >> 5 & 31) << 3, (v & 31) << 3]
        }
    }
}
extern "C" fn sample(l: i16, r: i16) {
    with(|s| s.audio.extend([l, r]));
}
extern "C" fn batch(p: *const i16, n: usize) -> usize {
    // SAFETY: the core passes n stereo frames.
    let v = unsafe { std::slice::from_raw_parts(p, n * 2) };
    with(|s| s.audio.extend_from_slice(v));
    n
}
extern "C" fn poll() {}
extern "C" fn input(port: u32, device: u32, _index: u32, id: u32) -> i16 {
    if port != 0 || device != 1 {
        return 0;
    }
    with(|s| {
        if id == 256 {
            s.pad as i16
        } else {
            (s.pad >> (id & 15) & 1) as i16
        }
    })
}

/// Controller buttons as libretro joypad bits.
pub mod pad {
    pub const B: u16 = 1;
    pub const SELECT: u16 = 1 << 2;
    pub const START: u16 = 1 << 3;
    pub const UP: u16 = 1 << 4;
    pub const DOWN: u16 = 1 << 5;
    pub const LEFT: u16 = 1 << 6;
    pub const RIGHT: u16 = 1 << 7;
    pub const A: u16 = 1 << 8;
}

/// Full cores this project replays on, when they are installed.
pub fn core_path(name: &str) -> Option<PathBuf> {
    let dir = std::env::var("LIBRETRO_DIR").unwrap_or_else(|_| "/usr/lib/libretro".into());
    let p = Path::new(&dir).join(format!("{name}_libretro.so"));
    p.is_file().then_some(p)
}

pub struct Console {
    handle: *mut c_void,
    run: extern "C" fn(),
    memory: extern "C" fn(u32) -> *mut u8,
    memory_size: extern "C" fn(u32) -> usize,
    pub rate: f64,
    pub frame: u64,
    dir: PathBuf,
    _rom: Vec<u8>,
    _owner: MutexGuard<'static, ()>,
}

const SAVE: u32 = 0;
const WORK: u32 = 2;

impl Console {
    /// Cold start. `save` is the battery RAM found on the cartridge, if any.
    #[cfg(target_os = "linux")]
    pub fn start(core: &Path, rom: &[u8], save: Option<&[u8]>) -> Result<Self, String> {
        let owner = OWNER.lock().unwrap_or_else(PoisonError::into_inner);
        let dir = std::env::temp_dir().join(format!("tokens4gb-{}", std::process::id()));
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        // A boot ROM is used only when the person running this supplies one.
        if let Some(boot) = std::env::var_os("TOKENS4GB_BOOT_ROM") {
            for n in ["dmg_boot.bin", "gb_bios.bin"] {
                std::fs::copy(&boot, dir.join(n)).map_err(|e| format!("boot ROM: {e}"))?;
            }
        }
        let mut forced = HashMap::new();
        let force = [
            ("sameboy_model", "Game Boy"),
            ("gambatte_gb_hwmode", "GB"),
            ("gambatte_gb_bootloader", "enabled"),
            ("gambatte_gb_colorization", "disabled"),
        ];
        for (k, v) in force {
            forced.insert(k.to_string(), CString::new(v).unwrap());
        }
        with(|s| {
            *s = State {
                forced,
                dir: CString::new(dir.to_string_lossy().as_bytes()).unwrap(),
                ..State::default()
            }
        });
        let file = CString::new(core.to_string_lossy().as_bytes()).unwrap();
        let rom = rom.to_vec();
        // SAFETY: symbols are looked up by name and cast to their libretro types.
        unsafe {
            let handle = dlopen(file.as_ptr(), 2);
            if handle.is_null() {
                return Err(format!("cannot load {}", core.display()));
            }
            let find = |n: &str| {
                let c = CString::new(n).unwrap();
                let p = dlsym(handle, c.as_ptr());
                if p.is_null() {
                    Err(format!("core lacks {n}"))
                } else {
                    Ok(p)
                }
            };
            macro_rules! call {
                ($n:literal, $t:ty) => {
                    std::mem::transmute::<*mut c_void, $t>(find($n)?)
                };
            }
            call!(
                "retro_set_environment",
                extern "C" fn(extern "C" fn(u32, *mut c_void) -> bool)
            )(environment);
            call!("retro_init", extern "C" fn())();
            call!(
                "retro_set_video_refresh",
                extern "C" fn(extern "C" fn(*const c_void, u32, u32, usize))
            )(video);
            call!(
                "retro_set_audio_sample",
                extern "C" fn(extern "C" fn(i16, i16))
            )(sample);
            call!(
                "retro_set_audio_sample_batch",
                extern "C" fn(extern "C" fn(*const i16, usize) -> usize)
            )(batch);
            call!("retro_set_input_poll", extern "C" fn(extern "C" fn()))(poll);
            call!(
                "retro_set_input_state",
                extern "C" fn(extern "C" fn(u32, u32, u32, u32) -> i16)
            )(input);
            let path = CString::new(dir.join("walkhome.gb").to_string_lossy().as_bytes()).unwrap();
            std::fs::write(dir.join("walkhome.gb"), &rom).map_err(|e| e.to_string())?;
            let game = Game {
                path: path.as_ptr(),
                data: rom.as_ptr() as _,
                size: rom.len(),
                meta: std::ptr::null(),
            };
            if !call!("retro_load_game", extern "C" fn(*const Game) -> bool)(&game) {
                return Err("core refused the image".into());
            }
            let mut av = [0u64; 16];
            call!("retro_get_system_av_info", extern "C" fn(*mut c_void))(av.as_mut_ptr() as _);
            let console = Self {
                handle,
                run: call!("retro_run", extern "C" fn()),
                memory: call!("retro_get_memory_data", extern "C" fn(u32) -> *mut u8),
                memory_size: call!("retro_get_memory_size", extern "C" fn(u32) -> usize),
                // Geometry is five 32-bit values, then fps and sample rate.
                rate: f64::from_bits(av[4]),
                frame: 0,
                dir,
                _rom: rom,
                _owner: owner,
            };
            if let Some(save) = save {
                let n = (console.memory_size)(SAVE).min(save.len());
                std::ptr::copy_nonoverlapping(save.as_ptr(), (console.memory)(SAVE), n);
            }
            Ok(console)
        }
    }
    #[cfg(not(target_os = "linux"))]
    pub fn start(_: &Path, _: &[u8], _: Option<&[u8]>) -> Result<Self, String> {
        Err("full-core replays are set up for Linux only".into())
    }

    /// One displayed frame with these buttons held.
    pub fn step(&mut self, buttons: u16) {
        with(|s| s.pad = buttons);
        (self.run)();
        self.frame += 1;
    }

    fn region(&self, id: u32) -> &[u8] {
        let (p, n) = ((self.memory)(id), (self.memory_size)(id));
        if p.is_null() {
            return &[];
        }
        // SAFETY: the core keeps this memory while the game is loaded, and it
        // only changes inside `step`, which needs `&mut self`.
        unsafe { std::slice::from_raw_parts(p, n) }
    }
    /// Work RAM, as if read at $C000.
    pub fn work(&self) -> &[u8] {
        self.region(WORK)
    }
    /// Battery RAM as it would survive a power cut now.
    pub fn save(&self) -> Vec<u8> {
        self.region(SAVE).to_vec()
    }
    /// Bytes at a console address, when the core shows that part of memory.
    pub fn peek(&self, at: usize, n: usize) -> Option<Vec<u8>> {
        let map = with(|s| s.map.clone());
        let (start, data, _) = map.into_iter().find(|r| at >= r.0 && at + n <= r.0 + r.2)?;
        // SAFETY: as in `region`, the core keeps this memory while loaded.
        Some(unsafe { std::slice::from_raw_parts((data as *const u8).add(at - start), n).to_vec() })
    }
    /// The picture as 160 by 144 shades, 0 lightest.
    pub fn shades(&self) -> Vec<u8> {
        with(|s| {
            let mut out = Vec::with_capacity(s.width * s.height);
            for y in 0..s.height {
                for x in 0..s.width {
                    let p = s.rgb(x, y);
                    let l = (p[0] * 3 + p[1] * 6 + p[2]) / 10;
                    out.push(3 - (l / 64).min(3) as u8);
                }
            }
            out
        })
    }
    pub fn size(&self) -> (usize, usize) {
        with(|s| (s.width, s.height))
    }
    /// Interleaved stereo since the last call.
    pub fn take_audio(&mut self) -> Vec<i16> {
        with(|s| std::mem::take(&mut s.audio))
    }
    pub fn ppm(&self) -> Vec<u8> {
        let (w, h) = self.size();
        let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
        for c in self.shades() {
            // A dusk tint for pictures in documents. The cartridge has no colour.
            out.extend([[238, 240, 214], [160, 170, 140], [84, 98, 92], [22, 28, 38]][c as usize]);
        }
        out
    }
}

impl Drop for Console {
    fn drop(&mut self) {
        #[cfg(target_os = "linux")]
        // SAFETY: the handle and its functions are still loaded here.
        unsafe {
            for n in [c"retro_unload_game", c"retro_deinit"] {
                let p = dlsym(self.handle, n.as_ptr());
                if !p.is_null() {
                    std::mem::transmute::<*mut c_void, extern "C" fn()>(p)();
                }
            }
            dlclose(self.handle);
        }
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}
