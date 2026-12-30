//! Read-only NVAPI telemetry for NVIDIA adapters whose driver answers neither
//! NVML nor the WDDM 2.4 sensor queries, such as Fermi GeForce cards on the
//! 391.xx driver. A call that fails leaves its field empty, never zero.

use std::ffi::c_void;

use super::{Library, Pci, Reading};
use windows::core::{s, w};

type Gpu = *mut c_void;
type Query = unsafe extern "C" fn(u32) -> *const c_void;
type Init = unsafe extern "C" fn() -> i32;
type Enum = unsafe extern "C" fn(*mut [Gpu; 64], *mut u32) -> i32;
type GetU32 = unsafe extern "C" fn(Gpu, *mut u32) -> i32;
type Thermal = unsafe extern "C" fn(Gpu, u32, *mut ThermalSettings) -> i32;
type Clocks = unsafe extern "C" fn(Gpu, *mut ClockFrequencies) -> i32;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Sensor {
    controller: i32,
    min: i32,
    max: i32,
    current: i32,
    target: i32,
}

#[repr(C)]
#[derive(Default)]
struct ThermalSettings {
    version: u32,
    count: u32,
    sensors: [Sensor; 3],
}

#[repr(C)]
#[derive(Default)]
struct ClockFrequencies {
    version: u32,
    /// Zero asks for the current frequencies.
    kind: u32,
    /// (present flags, kHz)
    domains: [[u32; 2]; 32],
}

/// `GPU` target of a thermal sensor, and the "all sensors" index.
const TARGET_GPU: i32 = 1;
const ALL_SENSORS: u32 = 15;
// The sizes the driver checks the version words against.
const _: () = assert!(size_of::<ThermalSettings>() == 68 && size_of::<ClockFrequencies>() == 264);

const GRAPHICS: usize = 0;
const MEMORY: usize = 4;

const fn version<T>(number: u32) -> u32 {
    size_of::<T>() as u32 | (number << 16)
}

pub(super) struct NvApi {
    gpus: Vec<(Gpu, u32, u32)>,
    thermal: Option<Thermal>,
    clocks: Option<Clocks>,
    tach: Option<GetU32>,
    unload: Option<Init>,
    _library: Library,
}

impl NvApi {
    pub(super) fn load() -> Option<Self> {
        let library = Library::load(w!("nvapi64.dll"))?;
        unsafe {
            let query: Query = library.export(s!("nvapi_QueryInterface"))?;
            macro_rules! function {
                ($id:expr, $type:ty) => {{
                    let address = query($id);
                    (!address.is_null())
                        .then(|| std::mem::transmute::<*const c_void, $type>(address))
                }};
            }
            let init = function!(0x0150_E828, Init)?;
            let enumerate = function!(0xE5AC_921F, Enum)?;
            let bus = function!(0x1BE0_B8E5, GetU32)?;
            let slot = function!(0x2A0A_350F, GetU32)?;
            if init() != 0 {
                return None;
            }
            let mut handles = [std::ptr::null_mut(); 64];
            let mut count = 0;
            let mut gpus = Vec::new();
            if enumerate(&mut handles, &mut count) == 0 {
                for &gpu in handles.iter().take(count as usize) {
                    let (mut b, mut d) = (0, 0);
                    if bus(gpu, &mut b) == 0 && slot(gpu, &mut d) == 0 {
                        gpus.push((gpu, b, d));
                    }
                }
            }
            Some(Self {
                gpus,
                thermal: function!(0xE364_0A56, Thermal),
                clocks: function!(0xDCB6_16C3, Clocks),
                tach: function!(0x5F60_8315, GetU32),
                unload: function!(0xD22B_DD7E, Init),
                _library: library,
            })
        }
    }

    pub(super) fn sample(&mut self, asked: &[Pci]) -> Vec<(Pci, Reading)> {
        asked
            .iter()
            .filter_map(|&pci| {
                let &(gpu, ..) = self
                    .gpus
                    .iter()
                    .find(|(_, bus, device)| (*bus, *device) == (pci.0, pci.1))?;
                Some((pci, self.read(gpu)))
            })
            .collect()
    }

    fn read(&self, gpu: Gpu) -> Reading {
        let mut reading = Reading::default();
        unsafe {
            if let Some(thermal) = self.thermal {
                let mut settings = ThermalSettings {
                    version: version::<ThermalSettings>(2),
                    ..Default::default()
                };
                if thermal(gpu, ALL_SENSORS, &mut settings) == 0 {
                    reading.temperature = settings
                        .sensors
                        .iter()
                        .take(settings.count as usize)
                        .find(|sensor| sensor.target == TARGET_GPU)
                        .filter(|sensor| (1..=150).contains(&sensor.current))
                        .map(|sensor| sensor.current as f32);
                }
            }
            if let Some(clocks) = self.clocks {
                let mut frequencies = ClockFrequencies {
                    version: version::<ClockFrequencies>(2),
                    ..Default::default()
                };
                if clocks(gpu, &mut frequencies) == 0 {
                    let mhz = |domain: usize| {
                        let [present, khz] = frequencies.domains[domain];
                        (present & 1 != 0 && khz >= 1000).then_some(khz / 1000)
                    };
                    reading.clock = mhz(GRAPHICS);
                    reading.memory_clock = mhz(MEMORY);
                }
            }
            if let Some(tach) = self.tach {
                let mut rpm = 0;
                if tach(gpu, &mut rpm) == 0 && (1..=20_000).contains(&rpm) {
                    reading.fan_rpm = Some(rpm);
                }
            }
        }
        reading
    }
}

impl Drop for NvApi {
    fn drop(&mut self) {
        if let Some(unload) = self.unload {
            unsafe {
                unload();
            }
        }
    }
}
