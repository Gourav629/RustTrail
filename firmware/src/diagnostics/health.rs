//! Device identity (boot_id), sequence counter, and runtime health diagnostics.

pub struct DeviceHealth {
    pub boot_id: String,
    sequence: u64,
}

impl DeviceHealth {
    pub fn new() -> Self {
        Self {
            boot_id: generate_boot_id(),
            sequence: 0,
        }
    }

    pub fn next_sequence(&mut self) -> u64 {
        self.sequence += 1;
        self.sequence
    }

    #[cfg(target_os = "espidf")]
    pub fn free_heap_bytes(&self) -> u32 {
        unsafe { esp_idf_svc::sys::esp_get_free_heap_size() }
    }
}

impl Default for DeviceHealth {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(target_os = "espidf")]
fn generate_boot_id() -> String {
    let a = unsafe { esp_idf_svc::sys::esp_random() };
    let b = unsafe { esp_idf_svc::sys::esp_random() };
    let c = unsafe { esp_idf_svc::sys::esp_random() };
    let d = unsafe { esp_idf_svc::sys::esp_random() };
    format!("{a:08x}-{b:08x}-{c:08x}-{d:08x}")
}

#[cfg(not(target_os = "espidf"))]
fn generate_boot_id() -> String {
    "host-test-boot-id".to_string()
}
