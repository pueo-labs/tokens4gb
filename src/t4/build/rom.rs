//! What the first bytes of a cartridge say, and whether they are true.

/// Where the Nintendo logo belongs. This kit leaves it empty.
const LOGO: std::ops::Range<usize> = 0x104..0x134;

/// What an emulator and a cartridge writer learn from an image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    pub title: String,
    /// The code of the cartridge board at $0147.
    pub board: u8,
    /// Bytes of save memory.
    pub save: usize,
    pub has_logo: bool,
}

/// Read and check the header of a whole image.
pub fn inspect(image: &[u8]) -> Result<Header, String> {
    if image.len() < 0x8000 {
        return Err(format!(
            "it has {} bytes, and the smallest cartridge has 32768",
            image.len()
        ));
    }
    let sum = image[0x134..0x14d]
        .iter()
        .fold(0u8, |sum, byte| sum.wrapping_sub(*byte).wrapping_sub(1));
    if sum != image[0x14d] {
        return Err("the sum at $014D is wrong, and a Game Boy would not start it".into());
    }
    if image[0x143] & 0xc0 == 0xc0 {
        return Err("it says that it only runs on a Game Boy Color".into());
    }
    let declared = match image[0x148] {
        code @ 0..=8 => 0x8000usize << code,
        code => return Err(format!("there is no size ${code:02X} for $0148")),
    };
    if image.len() != declared {
        return Err(format!(
            "it has {} bytes, and $0148 says {declared}",
            image.len()
        ));
    }
    let save = match image[0x149] {
        0 => 0,
        2 => 0x2000,
        3 => 0x8000,
        4 => 0x20000,
        5 => 0x10000,
        code => return Err(format!("there is no size ${code:02X} for $0149")),
    };
    let all = image[..0x14e].iter().chain(&image[0x150..]);
    let sum = all.fold(0u16, |sum, byte| sum.wrapping_add(u16::from(*byte)));
    if sum.to_be_bytes() != image[0x14e..0x150] {
        return Err("the sum of all its bytes at $014E is wrong, so a part was changed".into());
    }
    let title = image[0x134..0x143].iter().take_while(|byte| **byte != 0);
    Ok(Header {
        title: title
            .map(|&byte| match byte {
                b' '..=b'~' => byte as char,
                _ => '?',
            })
            .collect(),
        board: image[0x147],
        save,
        has_logo: image[LOGO].iter().any(|byte| *byte != 0),
    })
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// A whole image that does nothing, with `change` done before the sums.
    pub fn empty(change: impl Fn(&mut Vec<u8>)) -> Vec<u8> {
        let mut image = vec![0; 0x8000];
        image[0x134..0x138].copy_from_slice(b"TEST");
        change(&mut image);
        let sum = image[0x134..0x14d]
            .iter()
            .fold(0u8, |sum, byte| sum.wrapping_sub(*byte).wrapping_sub(1));
        image[0x14d] = sum;
        let sum = image.iter().fold(0u16, |s, b| s.wrapping_add((*b).into()));
        image[0x14e..0x150].copy_from_slice(&sum.to_be_bytes());
        image
    }

    #[test]
    fn a_header_is_believed_only_when_it_is_true() {
        let header = inspect(&empty(|_| ())).unwrap();
        assert_eq!((header.title.as_str(), header.save), ("TEST", 0));
        assert!(!header.has_logo);
        assert!(inspect(&empty(|image| image[0x104] = 1)).unwrap().has_logo);
        for (change, says) in [
            ((0x143, 0xc0), "Color"),
            ((0x148, 1), "$0148 says 65536"),
            ((0x148, 0x52), "no size $52"),
            ((0x149, 1), "no size $01"),
        ] {
            let problem = inspect(&empty(|image| image[change.0] = change.1)).unwrap_err();
            assert!(problem.contains(says), "{problem}");
        }
        for (at, says) in [(0x140, "$014D"), (0x4000, "$014E")] {
            let mut image = empty(|_| ());
            image[at] ^= 1;
            let problem = inspect(&image).unwrap_err();
            assert!(problem.contains(says), "{problem}");
        }
        assert!(inspect(&[0; 0x14f]).is_err());
        assert!(inspect(&[]).is_err());
    }
}
