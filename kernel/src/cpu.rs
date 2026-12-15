//! x86 CPU identification and feature discovery.
//!
//! This module reports hardware capabilities only. It does not enable optional
//! processor features such as AVX, SMEP, SMAP, PCID, or x2APIC; those require
//! coordinated control-register, MSR, page-table, and interrupt setup.

use core::arch::x86_64::__cpuid;
use crate::sync::SpinLock;

#[derive(Copy, Clone)]
pub struct CpuFeatures {
    pub apic: bool,
    pub x2apic: bool,
    pub sse: bool,
    pub sse2: bool,
    pub sse3: bool,
    pub avx: bool,
    pub avx2: bool,
    pub xsave: bool,
    pub nx: bool,
    pub long_mode: bool,
    pub syscall: bool,
    pub invariant_tsc: bool,
    pub one_gib_pages: bool,
    pub smep: bool,
    pub smap: bool,
    pub invpcid: bool,
}

impl CpuFeatures {
    const fn empty() -> Self {
        Self {
            apic: false,
            x2apic: false,
            sse: false,
            sse2: false,
            sse3: false,
            avx: false,
            avx2: false,
            xsave: false,
            nx: false,
            long_mode: false,
            syscall: false,
            invariant_tsc: false,
            one_gib_pages: false,
            smep: false,
            smap: false,
            invpcid: false,
        }
    }
}

#[derive(Copy, Clone)]
pub struct CpuInfo {
    pub vendor: [u8; 12],
    pub brand: [u8; 48],
    pub signature: u32,
    pub family: u16,
    pub model: u16,
    pub stepping: u8,
    pub max_basic_leaf: u32,
    pub max_extended_leaf: u32,
    pub features: CpuFeatures,
}

impl CpuInfo {
    const fn empty() -> Self {
        Self {
            vendor: [0; 12],
            brand: [0; 48],
            signature: 0,
            family: 0,
            model: 0,
            stepping: 0,
            max_basic_leaf: 0,
            max_extended_leaf: 0,
            features: CpuFeatures::empty(),
        }
    }

    pub fn brand_len(&self) -> usize {
        let mut length = self.brand.len();
        while length > 0 && (self.brand[length - 1] == 0 || self.brand[length - 1] == b' ') {
            length -= 1;
        }
        length
    }
}

static CPU_INFO: SpinLock<CpuInfo> = SpinLock::new(CpuInfo::empty());

/// Detect the boot processor's identity and supported architectural features.
pub fn init() {
    // SAFETY: CPUID is available in x86-64 mode.
    let basic = unsafe { __cpuid(0) };
    let extended = unsafe { __cpuid(0x8000_0000) };

    let mut info = CpuInfo::empty();
    info.max_basic_leaf = basic.eax;
    info.max_extended_leaf = extended.eax;

    info.vendor[0..4].copy_from_slice(&basic.ebx.to_le_bytes());
    info.vendor[4..8].copy_from_slice(&basic.edx.to_le_bytes());
    info.vendor[8..12].copy_from_slice(&basic.ecx.to_le_bytes());

    if info.max_basic_leaf >= 1 {
        // SAFETY: leaf 1 is advertised by the processor.
        let leaf = unsafe { __cpuid(1) };
        info.signature = leaf.eax;

        let base_family = (leaf.eax >> 8) & 0xF;
        let base_model = (leaf.eax >> 4) & 0xF;
        let extended_family = (leaf.eax >> 20) & 0xFF;
        let extended_model = (leaf.eax >> 16) & 0xF;

        info.family = if base_family == 0xF {
            (base_family + extended_family) as u16
        } else {
            base_family as u16
        };
        info.model = if base_family == 0x6 || base_family == 0xF {
            ((extended_model << 4) | base_model) as u16
        } else {
            base_model as u16
        };
        info.stepping = (leaf.eax & 0xF) as u8;

        info.features.apic = leaf.edx & (1 << 9) != 0;
        info.features.sse = leaf.edx & (1 << 25) != 0;
        info.features.sse2 = leaf.edx & (1 << 26) != 0;
        info.features.sse3 = leaf.ecx & (1 << 0) != 0;
        info.features.x2apic = leaf.ecx & (1 << 21) != 0;
        info.features.xsave = leaf.ecx & (1 << 26) != 0;
        info.features.avx = leaf.ecx & (1 << 28) != 0;
    }

    if info.max_basic_leaf >= 7 {
        // SAFETY: leaf 7 is advertised by the processor.
        let leaf = unsafe { core::arch::x86_64::__cpuid_count(7, 0) };
        info.features.avx2 = leaf.ebx & (1 << 5) != 0;
        info.features.smep = leaf.ebx & (1 << 7) != 0;
        info.features.invpcid = leaf.ebx & (1 << 10) != 0;
        info.features.smap = leaf.ebx & (1 << 20) != 0;
    }

    if info.max_extended_leaf >= 0x8000_0001 {
        // SAFETY: extended leaf 0x80000001 is advertised by the processor.
        let leaf = unsafe { core::arch::x86_64::__cpuid(0x8000_0001) };
        info.features.syscall = leaf.edx & (1 << 11) != 0;
        info.features.nx = leaf.edx & (1 << 20) != 0;
        info.features.one_gib_pages = leaf.edx & (1 << 26) != 0;
        info.features.long_mode = leaf.edx & (1 << 29) != 0;
    }

    if info.max_extended_leaf >= 0x8000_0007 {
        // SAFETY: extended leaf 0x80000007 is advertised by the processor.
        let leaf = unsafe { core::arch::x86_64::__cpuid(0x8000_0007) };
        info.features.invariant_tsc = leaf.edx & (1 << 8) != 0;
    }

    if info.max_extended_leaf >= 0x8000_0004 {
        for index in 0..3 {
            // SAFETY: all three brand-string leaves are advertised.
            let leaf = unsafe { core::arch::x86_64::__cpuid(0x8000_0002 + index) };
            let words = [leaf.eax, leaf.ebx, leaf.ecx, leaf.edx];
            for (word_index, word) in words.iter().enumerate() {
                let offset = index as usize * 16 + word_index * 4;
                info.brand[offset..offset + 4].copy_from_slice(&word.to_le_bytes());
            }
        }
    }

    *CPU_INFO.lock_irqsave() = info;

    crate::serial::ser_puts("cpu: CPUID identity and feature discovery complete\n");
}

/// Return a copy of the boot processor information.
pub fn info() -> CpuInfo {
    *CPU_INFO.lock_irqsave()
}
