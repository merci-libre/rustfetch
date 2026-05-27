use cpu::CPU;
use kernel::Kernel;
use memory::MemoryStats;
use time::Uptime;
pub struct Specifications {
    memory: MemoryStats,
    cpu: CPU,
    kernel: Kernel,
    uptime: Uptime,
}
impl Specifications {
    pub fn get_all() -> Specifications {
        let mut sys = sysinfo::System::new_all();
        sys.refresh_all();
        Specifications {
            memory: MemoryStats::get_info(&sys),
            cpu: CPU::get_info(&sys),
            kernel: Kernel::get_info(),
            uptime: Uptime::calculate_uptime(),
        }
    }
}

pub mod kernel {
    use sysinfo::System;
    pub struct Kernel {
        version: Option<String>,
        os: Option<String>,
    }
    impl Kernel {
        pub fn get_info() -> Kernel {
            Kernel {
                version: System::kernel_version(),
                os: System::os_version(),
            }
        }
    }
}
pub mod cpu {
    use sysinfo::{Cpu, System};

    pub struct CPU {
        model: Box<[String]>,
        cores: usize,
    }
    impl CPU {
        pub fn get_info(sys: &System) -> CPU {
            let cpus = sys.cpus();
            let mut names: Vec<String> = Vec::new();

            let mut previous_name = "";
            for cpu in cpus {
                let name = cpu.name();
                if previous_name != name {
                    names.push(name.to_string());
                }
                previous_name = name
            }
            let core_count = cpus.len();
            CPU {
                model: Box::from(names),
                cores: core_count,
            }
        }
    }
}
pub mod memory {
    use sysinfo::System;
    pub struct MemoryStats {
        total: u64,
        used: u64,
        free: u64,
        total_swap: u64,
    }
    impl MemoryStats {
        pub fn get_info(sys: &System) -> MemoryStats {
            MemoryStats {
                total: sys.total_memory(),
                used: sys.used_memory(),
                free: sys.free_memory(),
                total_swap: sys.total_swap(),
            }
        }
    }
}
pub mod time {
    use sysinfo;

    #[doc(hidden)]
    /// Data Structure for holding the information of the uptime.
    #[derive(Debug, Copy, Clone)]
    pub struct Uptime {
        uptime: u64,
        days: u64,
        hours: u8,
        minutes: u8,
        seconds: u8,
    }

    impl Uptime {
        pub fn calculate_uptime() -> Uptime {
            //! Calculates the uptime from the sys info crate.
            let uptime_sec = sysinfo::System::uptime();
            Uptime {
                uptime: uptime_sec,
                days: uptime_sec / 86400,
                hours: ((uptime_sec % 86400) / 3600) as u8,
                minutes: ((uptime_sec % 3600) % 60) as u8,
                seconds: (uptime_sec % 60) as u8,
            }
        }
        pub fn uptime(self) -> u64 {
            self.uptime
        }
        pub fn days(&self) -> u64 {
            //! return the days since last reboot
            self.days
        }
        pub fn hours(&self) -> u8 {
            //! return the hours since last reboot
            self.hours
        }
        pub fn minutes(&self) -> u8 {
            //! return the minutes since last reboot
            self.minutes
        }
        pub fn seconds(&self) -> u8 {
            //! return the seconds since last reboot
            self.seconds
        }
    }
}
