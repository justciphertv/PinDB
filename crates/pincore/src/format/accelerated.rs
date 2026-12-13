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

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse4.2")]
unsafe fn x86(crc: u32, bytes: &[u8]) -> u32 {
    use core::arch::x86_64::{_mm_crc32_u8, _mm_crc32_u64};
    let (words, tail) = bytes.as_chunks::<8>();
    let mut crc = u64::from(crc);
    for &word in words {
        crc = _mm_crc32_u64(crc, u64::from_le_bytes(word));
    }
    tail.iter()
        .fold(crc as u32, |crc, &byte| _mm_crc32_u8(crc, byte))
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
#[target_feature(enable = "crc")]
unsafe fn arm(mut crc: u32, bytes: &[u8]) -> u32 {
    use core::arch::aarch64::{__crc32cb, __crc32cd};
    let (words, tail) = bytes.as_chunks::<8>();
    for &word in words {
        crc = __crc32cd(crc, u64::from_le_bytes(word));
    }
    tail.iter().fold(crc, |crc, &byte| __crc32cb(crc, byte))
}
