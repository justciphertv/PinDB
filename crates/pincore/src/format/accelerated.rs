// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

//! CPU-specific CRC32C rounds. Feature detection guards every call to a
//! target-feature function. Byte arrays permit unaligned input without casts.

pub(super) fn update(crc: u32, bytes: &[u8]) -> Option<u32> {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    if std::arch::is_x86_feature_detected!("sse4.2") {
        // SAFETY: the runtime feature test applies to the executing CPU.
        return Some(unsafe { x86(crc, bytes) });
    }
    #[cfg(target_arch = "aarch64")]
    if std::arch::is_aarch64_feature_detected!("crc") {
        // SAFETY: the runtime feature test applies to the executing CPU.
        return Some(unsafe { arm(crc, bytes) });
    }
    None
}

/// Bytes in each of the three streams of an interleaved round.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
const CHUNK: usize = 512;

/// Advances a raw CRC register over a fixed run of zero bytes: `apply(x)` is the register
/// after `x` absorbs that many zeros. The map is linear, so four byte tables give it.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
struct Shift([[u32; 256]; 4]);

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
impl Shift {
    fn new(zeros: impl Fn(u32) -> u32) -> Self {
        let mut tables = [[0; 256]; 4];
        for (lane, table) in tables.iter_mut().enumerate() {
            for (byte, entry) in table.iter_mut().enumerate() {
                *entry = zeros((byte as u32) << (8 * lane));
            }
        }
        Self(tables)
    }

    fn apply(&self, x: u32) -> u32 {
        let [b0, b1, b2, b3] = x.to_le_bytes();
        self.0[0][usize::from(b0)]
            ^ self.0[1][usize::from(b1)]
            ^ self.0[2][usize::from(b2)]
            ^ self.0[3][usize::from(b3)]
    }
}

/// Shifts by one and by two chunks.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
struct Shifts {
    one: Shift,
    two: Shift,
}

#[cfg(target_arch = "x86_64")]
fn x86_shifts() -> &'static Shifts {
    static SHIFTS: std::sync::OnceLock<Shifts> = std::sync::OnceLock::new();
    SHIFTS.get_or_init(|| Shifts {
        // SAFETY: only reached from `x86`, which runs after the sse4.2 feature test.
        one: Shift::new(|x| unsafe { x86_serial(x, &[0; CHUNK]) }),
        two: Shift::new(|x| unsafe { x86_serial(x, &[0; 2 * CHUNK]) }),
    })
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse4.2")]
unsafe fn x86_serial(crc: u32, bytes: &[u8]) -> u32 {
    use core::arch::x86_64::{_mm_crc32_u8, _mm_crc32_u64};
    let (words, tail) = bytes.as_chunks::<8>();
    let mut crc = u64::from(crc);
    for &word in words {
        crc = _mm_crc32_u64(crc, u64::from_le_bytes(word));
    }
    tail.iter()
        .fold(crc as u32, |crc, &byte| _mm_crc32_u8(crc, byte))
}

/// Three independent streams per round hide the instruction's latency; each round's three
/// registers are then combined by shifting the earlier ones over the later bytes.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse4.2")]
unsafe fn x86(mut crc: u32, bytes: &[u8]) -> u32 {
    use core::arch::x86_64::_mm_crc32_u64;
    if bytes.len() < 3 * CHUNK {
        // SAFETY: this function's own target feature covers the callee's.
        return unsafe { x86_serial(crc, bytes) };
    }
    let shifts = x86_shifts();
    let (rounds, rest) = bytes.as_chunks::<{ 3 * CHUNK }>();
    for round in rounds {
        let (a, bc) = round.split_at(CHUNK);
        let (b, c) = bc.split_at(CHUNK);
        let (mut ca, mut cb, mut cc) = (u64::from(crc), 0_u64, 0_u64);
        for ((wa, wb), wc) in a
            .as_chunks::<8>()
            .0
            .iter()
            .zip(b.as_chunks::<8>().0)
            .zip(c.as_chunks::<8>().0)
        {
            ca = _mm_crc32_u64(ca, u64::from_le_bytes(*wa));
            cb = _mm_crc32_u64(cb, u64::from_le_bytes(*wb));
            cc = _mm_crc32_u64(cc, u64::from_le_bytes(*wc));
        }
        crc = shifts.two.apply(ca as u32) ^ shifts.one.apply(cb as u32) ^ cc as u32;
    }
    // SAFETY: as above.
    unsafe { x86_serial(crc, rest) }
}

#[cfg(target_arch = "x86")]
#[target_feature(enable = "sse4.2")]
unsafe fn x86(mut crc: u32, bytes: &[u8]) -> u32 {
    use core::arch::x86::{_mm_crc32_u8, _mm_crc32_u32};
    let (words, tail) = bytes.as_chunks::<4>();
    for &word in words {
        crc = _mm_crc32_u32(crc, u32::from_le_bytes(word));
    }
    tail.iter().fold(crc, |crc, &byte| _mm_crc32_u8(crc, byte))
}

#[cfg(target_arch = "aarch64")]
fn arm_shifts() -> &'static Shifts {
    static SHIFTS: std::sync::OnceLock<Shifts> = std::sync::OnceLock::new();
    SHIFTS.get_or_init(|| Shifts {
        // SAFETY: only reached from `arm`, which runs after the crc feature test.
        one: Shift::new(|x| unsafe { arm_serial(x, &[0; CHUNK]) }),
        two: Shift::new(|x| unsafe { arm_serial(x, &[0; 2 * CHUNK]) }),
    })
}

#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "crc")]
unsafe fn arm_serial(mut crc: u32, bytes: &[u8]) -> u32 {
    use core::arch::aarch64::{__crc32cb, __crc32cd};
    let (words, tail) = bytes.as_chunks::<8>();
    for &word in words {
        crc = __crc32cd(crc, u64::from_le_bytes(word));
    }
    tail.iter().fold(crc, |crc, &byte| __crc32cb(crc, byte))
}

#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "crc")]
unsafe fn arm(mut crc: u32, bytes: &[u8]) -> u32 {
    use core::arch::aarch64::__crc32cd;
    if bytes.len() < 3 * CHUNK {
        // SAFETY: this function's own target feature covers the callee's.
        return unsafe { arm_serial(crc, bytes) };
    }
    let shifts = arm_shifts();
    let (rounds, rest) = bytes.as_chunks::<{ 3 * CHUNK }>();
    for round in rounds {
        let (a, bc) = round.split_at(CHUNK);
        let (b, c) = bc.split_at(CHUNK);
        let (mut ca, mut cb, mut cc) = (crc, 0_u32, 0_u32);
        for ((wa, wb), wc) in a
            .as_chunks::<8>()
            .0
            .iter()
            .zip(b.as_chunks::<8>().0)
            .zip(c.as_chunks::<8>().0)
        {
            ca = __crc32cd(ca, u64::from_le_bytes(*wa));
            cb = __crc32cd(cb, u64::from_le_bytes(*wb));
            cc = __crc32cd(cc, u64::from_le_bytes(*wc));
        }
        crc = shifts.two.apply(ca) ^ shifts.one.apply(cb) ^ cc;
    }
    // SAFETY: as above.
    unsafe { arm_serial(crc, rest) }
}
