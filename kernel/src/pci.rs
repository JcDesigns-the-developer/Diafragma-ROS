//! PCI configuration-space discovery for x86 systems.
//!
//! This is the legacy PCI Configuration Mechanism #1 implementation. It is a
//! discovery layer, not yet a complete PCI driver framework: it records device
//! identity and BAR values but deliberately does not size BARs or enable bus
//! mastering until DMA and interrupt ownership are implemented.

use core::arch::asm;

use crate::sync::SpinLock;

const CONFIG_ADDRESS: u16 = 0x0CF8;
const CONFIG_DATA: u16 = 0x0CFC;
const MAX_DEVICES: usize = 256;
const MAX_BUSES: u16 = 256;
const DEVICES_PER_BUS: u8 = 32;
const FUNCTIONS_PER_DEVICE: u8 = 8;

#[derive(Copy, Clone)]
pub struct PciDevice {
    pub bus: u8,
    pub device: u8,
    pub function: u8,
    pub vendor_id: u16,
    pub device_id: u16,
    pub revision: u8,
    pub programming_interface: u8,
    pub subclass: u8,
    pub class_code: u8,
    pub header_type: u8,
    pub interrupt_line: u8,
    pub interrupt_pin: u8,
    pub bars: [u32; 6],
}

impl PciDevice {
    const EMPTY: Self = Self {
        bus: 0,
        device: 0,
        function: 0,
        vendor_id: 0xFFFF,
        device_id: 0xFFFF,
        revision: 0,
        programming_interface: 0,
        subclass: 0,
        class_code: 0,
        header_type: 0,
        interrupt_line: 0xFF,
        interrupt_pin: 0,
        bars: [0; 6],
    };
}

struct Registry {
    devices: [PciDevice; MAX_DEVICES],
    count: usize,
    overflow: usize,
    initialized: bool,
}

impl Registry {
    const fn new() -> Self {
        Self {
            devices: [PciDevice::EMPTY; MAX_DEVICES],
            count: 0,
            overflow: 0,
            initialized: false,
        }
    }
}

static CONFIG_LOCK: SpinLock<()> = SpinLock::new(());
static REGISTRY: SpinLock<Registry> = SpinLock::new(Registry::new());

#[inline]
fn address(bus: u8, device: u8, function: u8, offset: u8) -> u32 {
    0x8000_0000
        | ((bus as u32) << 16)
        | ((device as u32) << 11)
        | ((function as u32) << 8)
        | ((offset as u32) & 0xFC)
}

#[inline]
unsafe fn outl(port: u16, value: u32) {
    // SAFETY: PCI mechanism #1 owns ports CF8-CFF during this operation.
    unsafe {
        asm!(
            "out dx, eax",
            in("dx") port,
            in("eax") value,
            options(nomem, nostack, preserves_flags)
        );
    }
}

#[inline]
unsafe fn inl(port: u16) -> u32 {
    let value: u32;
    // SAFETY: reads the data register after selecting a PCI config address.
    unsafe {
        asm!(
            "in eax, dx",
            in("dx") port,
            out("eax") value,
            options(nomem, nostack, preserves_flags)
        );
    }
    value
}

/// Read one aligned 32-bit PCI configuration register.
pub fn read_config_u32(bus: u8, device: u8, function: u8, offset: u8) -> Option<u32> {
    if device >= DEVICES_PER_BUS || function >= FUNCTIONS_PER_DEVICE || offset > 0xFC {
        return None;
    }

    let _guard = CONFIG_LOCK.lock_irqsave();
    // SAFETY: the address is validated and both accesses are to mechanism #1.
    unsafe {
        outl(CONFIG_ADDRESS, address(bus, device, function, offset));
        Some(inl(CONFIG_DATA))
    }
}

/// Write one aligned 32-bit PCI configuration register.
pub fn write_config_u32(
    bus: u8,
    device: u8,
    function: u8,
    offset: u8,
    value: u32,
) -> bool {
    if device >= DEVICES_PER_BUS || function >= FUNCTIONS_PER_DEVICE || offset > 0xFC {
        return false;
    }

    let _guard = CONFIG_LOCK.lock_irqsave();
    // SAFETY: the address is validated and both accesses are to mechanism #1.
    unsafe {
        outl(CONFIG_ADDRESS, address(bus, device, function, offset));
        outl(CONFIG_DATA, value);
    }
    true
}

#[inline]
fn read_u16(bus: u8, device: u8, function: u8, offset: u8) -> u16 {
    let Some(value) = read_config_u32(bus, device, function, offset & !3) else {
        return 0xFFFF;
    };
    ((value >> ((offset & 2) * 8)) & 0xFFFF) as u16
}

#[inline]
fn read_u8(bus: u8, device: u8, function: u8, offset: u8) -> u8 {
    let Some(value) = read_config_u32(bus, device, function, offset & !3) else {
        return 0xFF;
    };
    ((value >> ((offset & 3) * 8)) & 0xFF) as u8
}

fn discover_device(bus: u8, device: u8, function: u8) -> Option<PciDevice> {
    let vendor_id = read_u16(bus, device, function, 0x00);
    if vendor_id == 0xFFFF {
        return None;
    }

    let device_id = read_u16(bus, device, function, 0x02);
    let class_register = read_config_u32(bus, device, function, 0x08)?;
    let header_type = read_u8(bus, device, function, 0x0E);

    let mut bars = [0u32; 6];
    if header_type & 0x7F == 0 {
        for (index, bar) in bars.iter_mut().enumerate() {
            *bar = read_config_u32(bus, device, function, 0x10 + (index as u8 * 4))
                .unwrap_or(0);
        }
    } else if header_type & 0x7F == 1 {
        for (index, bar) in bars.iter_mut().take(2).enumerate() {
            *bar = read_config_u32(bus, device, function, 0x10 + (index as u8 * 4))
                .unwrap_or(0);
        }
    }

    Some(PciDevice {
        bus,
        device,
        function,
        vendor_id,
        device_id,
        revision: (class_register & 0xFF) as u8,
        programming_interface: ((class_register >> 8) & 0xFF) as u8,
        subclass: ((class_register >> 16) & 0xFF) as u8,
        class_code: ((class_register >> 24) & 0xFF) as u8,
        header_type,
        interrupt_line: read_u8(bus, device, function, 0x3C),
        interrupt_pin: read_u8(bus, device, function, 0x3D),
        bars,
    })
}

/// Enumerate PCI functions across all 256 buses.
///
/// The scan is bounded and uses only port I/O and fixed storage. It does not
/// enable devices, claim BARs, configure DMA, or install interrupt handlers.
pub fn init() {
    let mut discovered = [PciDevice::EMPTY; MAX_DEVICES];
    let mut count = 0usize;
    let mut overflow = 0usize;

    for bus in 0..MAX_BUSES {
        for device in 0..DEVICES_PER_BUS {
            if read_u16(bus as u8, device, 0, 0x00) == 0xFFFF {
                continue;
            }

            let header = read_u8(bus as u8, device, 0, 0x0E);
            let functions = if header & 0x80 != 0 { 8 } else { 1 };

            for function in 0..functions {
                if let Some(found) = discover_device(bus as u8, device, function) {
                    if count < MAX_DEVICES {
                        discovered[count] = found;
                        count += 1;
                    } else {
                        overflow += 1;
                    }
                }
            }
        }
    }

    let mut registry = REGISTRY.lock_irqsave();
    registry.devices = discovered;
    registry.count = count;
    registry.overflow = overflow;
    registry.initialized = true;
    drop(registry);

    crate::serial::ser_puts("pci: configuration scan complete\n");
}

/// Return the number of discovered PCI functions.
pub fn count() -> usize {
    REGISTRY.lock_irqsave().count
}

/// Return a copy of a discovered device by registry index.
pub fn get(index: usize) -> Option<PciDevice> {
    let registry = REGISTRY.lock_irqsave();
    if !registry.initialized || index >= registry.count {
        return None;
    }
    Some(registry.devices[index])
}

/// Find the first function matching a PCI class and subclass.
pub fn find_class(class_code: u8, subclass: u8) -> Option<PciDevice> {
    let registry = REGISTRY.lock_irqsave();
    if !registry.initialized {
        return None;
    }

    registry.devices[..registry.count]
        .iter()
        .find(|entry| entry.class_code == class_code && entry.subclass == subclass)
        .copied()
}

/// Return the number of discovered functions that did not fit in the registry.
pub fn overflow_count() -> usize {
    REGISTRY.lock_irqsave().overflow
}

/// Return whether PCI enumeration has completed.
pub fn is_initialized() -> bool {
    REGISTRY.lock_irqsave().initialized
}
